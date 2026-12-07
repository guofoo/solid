//! N-157, ruling 1: at the close a direction outranks a typed length. Ruling 1b: a close that is
//! squared moves the last corner alone, before the relations are added. The tables are generated
//! from the lists that define the class: the chains (the stepped shaft, the L, a U, a staircase of
//! 20, one with a typed angle; clicked chains for 1b), how each is closed (Return, a click on the
//! first corner, a typed length that lands on it), the closing side's direction (as drawn, and
//! the whole chain turned a quarter so that it is the other axis), and for the typed chains which
//! length is then changed (each typed one in turn, by +2 mm). Each cell asserts on the saved
//! file: every corner where the hand puts it (so every side the cue called horizontal or vertical
//! is so), the freedom, the receipt, and for the shaft and the L the built volume of the Revolve
//! and the Extrude against the hand figure.
use super::*;
use solid_engine::{Constraint, MeshEngine, Plane};
use solid_model::{Document, ItemId, LooseCurve, RevolveAxis, SketchPoint, SketchTie};

/// A typed segment: its direction in degrees, its length, and whether the angle is typed with it
/// ("52 180") rather than shown by the pointer.
#[derive(Clone, Copy, Debug)]
struct Typed {
    degrees: f64,
    length: f64,
    angle: bool,
}

const fn t(degrees: f64, length: f64) -> Typed {
    Typed { degrees, length, angle: false }
}

const fn a(degrees: f64, length: f64) -> Typed {
    Typed { degrees, length, angle: true }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Close {
    Return,
    Click,
    TypedBack,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Solid {
    None,
    /// Revolved about the closing side's axis.
    Revolve,
    /// Extruded 10.
    Extrude,
}

struct Chain {
    name: &'static str,
    segments: Vec<Typed>,
    closes: &'static [Close],
    solid: Solid,
}

fn chains() -> Vec<Chain> {
    let all: &'static [Close] = &[Close::Return, Close::Click, Close::TypedBack];
    // Up 36, then nine steps of 4 along and 4 down: 19 typed sides and the closing one, 20.
    let mut stairs = vec![t(90., 36.)];
    stairs.extend((0..18).map(|k| if k % 2 == 0 { t(0., 4.) } else { t(270., 4.) }));
    vec![
        // The changelog's stepped shaft (by-hand session 12, finding 1): Return on the axis.
        Chain { name: "shaft", segments: vec![t(90., 10.), t(0., 30.), t(90., 5.), t(0., 40.), t(270., 3.), t(0., 25.), t(270., 12.)], closes: all, solid: Solid::Revolve },
        // The L bracket: 60, 8, "52 180", 32, "8 180", and 40 back to the first corner.
        Chain { name: "L", segments: vec![t(0., 60.), t(90., 8.), a(180., 52.), t(90., 32.), a(180., 8.)], closes: all, solid: Solid::Extrude },
        Chain { name: "U", segments: vec![t(0., 50.), t(90., 30.), t(180., 10.), t(270., 20.), t(180., 30.), t(90., 20.), t(180., 10.)], closes: all, solid: Solid::None },
        Chain { name: "staircase of 20", segments: stairs, closes: all, solid: Solid::None },
        // A typed angle: 40 along, then 50 at 143.13 degrees (a 3-4-5 triangle) to above the
        // start. Its last corner is not exactly above the start in floating point, so a typed
        // length cannot land on the first corner: Return and a click only.
        Chain { name: "typed angle", segments: vec![t(0., 40.), a(143.130_102_354_155_98, 50.)], closes: &[Close::Return, Close::Click], solid: Solid::None },
    ]
}

/// The unit vector along `degrees`, exact along the axes.
fn unit(degrees: f64) -> P2 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let clean = |v: f64| if v.abs() < 1e-12 { 0. } else if (v.abs() - 1.).abs() < 1e-12 { v.signum() } else { v };
    [clean(cos), clean(sin)]
}

/// The corners by hand: the typed lengths (one changed), the length that gives way
/// ([`traded`]) taken as what makes the close square.
fn corners(segments: &[Typed], traded: usize, changed: Option<usize>) -> Vec<P2> {
    let vectors: Vec<P2> = segments.iter().enumerate().map(|(k, s)| {
        let l = s.length + if changed == Some(k) { 2. } else { 0. };
        let u = unit(s.degrees);
        [l * u[0], l * u[1]]
    }).collect();
    let end: P2 = vectors.iter().fold([0., 0.], |p, v| [p[0] + v[0], p[1] + v[1]]);
    // The closing side's axis: the coordinate across it is the start's (0).
    let across = closing_across(segments);
    let u = unit(segments[traded].degrees);
    let s = vectors[traded][across] - end[across];
    let mut out = vec![[0., 0.]];
    let mut p = [0., 0.];
    for (k, v) in vectors.iter().enumerate() {
        let v = if k == traded { let l = s / u[across]; [l * u[0], l * u[1]] } else { *v };
        p = [p[0] + v[0], p[1] + v[1]];
        out.push(p);
    }
    out
}

/// The coordinate across the closing side: 1 (y) for a horizontal closing side, 0 for vertical.
fn closing_across(segments: &[Typed]) -> usize {
    let end = segments.iter().fold([0., 0.], |p, s| { let u = unit(s.degrees); [p[0] + s.length * u[0], p[1] + s.length * u[1]] });
    if end[0].abs() > end[1].abs() { 1 } else { 0 }
}

/// N-168, 3, by hand: of the segments not parallel to the closing side, those that run back
/// across it (against the first of them), the longest, the later of two equal.
fn traded(segments: &[Typed]) -> usize {
    let across = closing_across(segments);
    let run = |k: usize| unit(segments[k].degrees)[across] * segments[k].length;
    let crossing: Vec<usize> = (0..segments.len()).filter(|&k| run(k).abs() > 1e-9).collect();
    let forward = run(crossing[0]).signum();
    let mut back: Vec<usize> = crossing.into_iter().filter(|&k| run(k) * forward < 0.).collect();
    back.sort_by(|&x, &y| segments[x].length.total_cmp(&segments[y].length).then(x.cmp(&y)));
    *back.last().unwrap()
}

fn turned(segments: &[Typed]) -> Vec<Typed> {
    segments.iter().map(|s| Typed { degrees: (s.degrees + 90.) % 360., ..*s }).collect()
}

/// Draw the chain through the tool from the origin and close it.
fn draw(segments: &[Typed], close: Close) -> (Document, ItemId, String) {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    assert_eq!(d.place([0., 0.], 0.1, Placement { point: None, free: false }), Effect::Preview);
    let mut corner = [0., 0.];
    for s in segments {
        let u = unit(s.degrees);
        d.hover([corner[0] + 6. * u[0], corner[1] + 6. * u[1]]);
        let text = if s.angle { format!("{} {}", s.length, s.degrees) } else { s.length.to_string() };
        assert_eq!(d.typed(&text), Effect::Preview, "{text}");
        corner = *d.corners.last().unwrap();
    }
    let effect = match close {
        Close::Return => {
            let l = corner[0].hypot(corner[1]);
            d.hover([corner[0] * (1. - 6. / l), corner[1] * (1. - 6. / l)]);
            d.close()
        }
        Close::Click => d.place([0., 0.], 0.1, Placement { point: None, free: false }),
        Close::TypedBack => {
            let l = corner[0].hypot(corner[1]);
            d.hover([corner[0] * (1. - 6. / l), corner[1] * (1. - 6. / l)]);
            d.typed(&crate::fields::show_number(l))
        }
    };
    let shown = format!("{effect:?}");
    let receipt = d.commit(&mut doc, id, effect);
    assert!(!d.in_progress(), "{segments:?} {close:?}: {shown}: {receipt}");
    (doc, id, receipt)
}

/// The saved file, opened again.
fn saved(doc: &Document) -> Document {
    Document::from_json(&doc.save_snapshot().into_document().to_json()).unwrap()
}

fn outline_corners(doc: &Document, id: ItemId) -> Vec<P2> {
    let profile = doc.profile_of(id).unwrap();
    assert_eq!(profile.outlines.len(), 1);
    let Outline::Path { start, segments } = &profile.outlines[0] else { panic!("{:?}", profile.outlines) };
    let mut out = vec![*start];
    out.extend(segments.iter().map(|s| match *s { Segment::Line { to } | Segment::Arc { to, .. } => to }));
    if out.last() == Some(start) { out.pop(); }
    out
}

/// Whether the outline's corners are these, in either direction from any corner.
fn same_corners(got: &[P2], want: &[P2]) -> bool {
    let near = |p: P2, q: P2| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6;
    got.len() == want.len() && (0..got.len()).any(|shift| {
        (0..got.len()).all(|k| near(got[(k + shift) % got.len()], want[k]))
            || (0..got.len()).all(|k| near(got[(shift + got.len() - k) % got.len()], want[k]))
    })
}

/// The hand figure: the polygon's area times 10 for the Extrude; for the Revolve, the polygon
/// turned about the closing side's axis (the sketch's horizontal axis, or its vertical one).
fn hand_volume(solid: Solid, corners: &[P2], across: usize) -> f64 {
    let n = corners.len();
    let edges = (0..n).map(|k| (corners[k], corners[(k + 1) % n]));
    match solid {
        Solid::Extrude => 10. * edges.map(|(p, q)| p[0] * q[1] - q[0] * p[1]).sum::<f64>().abs() / 2.,
        Solid::Revolve => {
            let along = 1 - across;
            std::f64::consts::PI / 3. * edges.map(|(p, q)| (q[along] - p[along]) * (p[across] * p[across] + p[across] * q[across] + q[across] * q[across])).sum::<f64>().abs()
        }
        Solid::None => unreachable!(),
    }
}

fn built_volume(doc: &mut Document, id: ItemId, solid: Solid, across: usize) -> f64 {
    let feature = match solid {
        Solid::Extrude => doc.extrude(id, 10.).unwrap(),
        Solid::Revolve => doc.revolve_from_sketch(id, if across == 1 { RevolveAxis::Horizontal } else { RevolveAxis::Vertical }, 360.).unwrap(),
        Solid::None => unreachable!(),
    };
    let mesh = MeshEngine::new().build_within(&doc.tagged_solid_of(feature).unwrap(), crate::worker_failures::GATE_WAIT).unwrap();
    assert!(mesh.exact);
    mesh.volume
}

/// The id of the Length on the side from corner `k` to the next, `value` long.
fn length_on(doc: &Document, id: ItemId, from: P2, to: P2) -> Option<(u32, f64)> {
    let g = doc.sketch_geometry(id).unwrap();
    let at = |p: u32| g.points.iter().find(|r| r.0 == p).unwrap().1;
    let near = |p: P2, q: P2| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6;
    g.constraints.iter().find_map(|&(cid, c)| match c {
        Constraint::Length(curve, v) => {
            let (p, q) = g.curves.iter().find(|r| r.0 == curve)?.1.ends()?;
            let (p, q) = (at(p), at(q));
            ((near(p, from) && near(q, to)) || (near(p, to) && near(q, from))).then_some((cid, v))
        }
        _ => None,
    })
}

#[test]
fn at_the_close_a_direction_outranks_a_typed_length_in_every_chain_close_direction_and_edit() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for chain in chains() {
        for turn in [false, true] {
            let segments = if turn { turned(&chain.segments) } else { chain.segments.clone() };
            let across = closing_across(&segments);
            let j = traded(&segments);
            for &close in chain.closes {
                let cell = format!("{}, {}, closed by {close:?}", chain.name, if across == 1 { "closing side horizontal" } else { "closing side vertical" });
                let (doc, id, receipt) = draw(&segments, close);
                let doc = saved(&doc);
                let typed_lengths = segments.len() - 1;
                let note = format!("The length of Line {}, {} mm, follows from the close and was not added", j + 1, crate::fields::show_number(segments[j].length));
                if !receipt.ends_with(&note) {
                    failures.push(format!("{cell}: receipt {receipt:?}, want it to end {note:?}"));
                }
                let lengths = doc.sketch_geometry(id).unwrap().constraints.iter().filter(|(_, c)| matches!(c, Constraint::Length(..))).count();
                if lengths != typed_lengths {
                    failures.push(format!("{cell}: {lengths} lengths, want {typed_lengths}"));
                }
                // As closed, then each typed length that was kept, changed by +2 mm.
                let edits = std::iter::once(None).chain((0..segments.len()).filter(|&k| k != j).map(Some));
                for changed in edits {
                    cells += 1;
                    let cell = format!("{cell}, {}", changed.map_or("as closed".to_owned(), |k| format!("side {} +2", k + 1)));
                    let want = corners(&segments, j, None);
                    let mut doc = doc.build_snapshot();
                    if let Some(k) = changed {
                        let Some((cid, v)) = length_on(&doc, id, want[k], want[(k + 1) % want.len()]) else {
                            failures.push(format!("{cell}: no length on side {}", k + 1));
                            continue;
                        };
                        if let Err(e) = doc.sketch_set_dimension(id, cid, v + 2.) {
                            failures.push(format!("{cell}: the edit was refused: {e}"));
                            continue;
                        }
                    }
                    let mut doc = saved(&doc);
                    let want = corners(&segments, j, changed);
                    let got = outline_corners(&doc, id);
                    let freedom = doc.sketch_state(id).unwrap().freedom;
                    if !same_corners(&got, &want) || freedom != 0 {
                        failures.push(format!("{cell}: corners {got:?}, want {want:?}; freedom {freedom}, want 0"));
                        continue;
                    }
                    if chain.solid != Solid::None {
                        let (built, hand) = (built_volume(&mut doc, id, chain.solid, across), hand_volume(chain.solid, &want, across));
                        if (built - hand).abs() > 1e-6 * hand {
                            failures.push(format!("{cell}: {:?} volume {built}, want {hand} by hand", chain.solid));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cells, 236);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// The designer's two cases by their own figures (by-hand session 12, finding 1).
#[test]
fn the_shaft_meant_and_the_l_meant_after_the_designers_first_edit() {
    let shaft = &chains()[0];
    let (doc, id, receipt) = draw(&shaft.segments, Close::Return);
    assert_eq!(receipt, "Outline added: 4 horizontal, 4 vertical, 6 length dimension, 1 coincident with the origin. \
        The length of Line 7, 12 mm, follows from the close and was not added");
    let mut before = saved(&doc);
    assert!((built_volume(&mut before, id, Solid::Revolve, 1) - std::f64::consts::PI * 15600.).abs() < 1e-6);
    // Length 1, 10 to 12: the last step is 14 and the line on the axis stays on it.
    let mut doc = saved(&doc);
    let (cid, _) = length_on(&doc, id, [0., 0.], [0., 10.]).unwrap();
    doc.sketch_set_dimension(id, cid, 12.).unwrap();
    let mut doc = saved(&doc);
    assert!(same_corners(&outline_corners(&doc, id), &[[0., 0.], [0., 12.], [30., 12.], [30., 17.], [70., 17.], [70., 14.], [95., 14.], [95., 0.]]));
    let v = built_volume(&mut doc, id, Solid::Revolve, 1);
    assert!((v - std::f64::consts::PI * 20780.).abs() < 1e-6, "{v}: pi x 20780 = 65282.30 meant, 64884.36 made on main");

    let l = &chains()[1];
    let (doc, id, receipt) = draw(&l.segments, Close::TypedBack);
    assert_eq!(receipt, "Outline added: 3 horizontal, 3 vertical, 4 length dimension, 1 coincident with the origin. \
        The length of Line 3, 52 mm, follows from the close and was not added");
    // Length 1, 60 to 70: the back stays vertical and the upright stays 8 (N-168, 3: "the
    // inside length 52 is the one that should have given way").
    let mut doc = saved(&doc);
    let (cid, _) = length_on(&doc, id, [0., 0.], [60., 0.]).unwrap();
    doc.sketch_set_dimension(id, cid, 70.).unwrap();
    let mut doc = saved(&doc);
    assert!(same_corners(&outline_corners(&doc, id), &[[0., 0.], [70., 0.], [70., 8.], [8., 8.], [8., 40.], [0., 40.]]));
    let v = built_volume(&mut doc, id, Solid::Extrude, 0);
    assert!((v - 10. * (70. * 8. + 8. * 32.)).abs() < 1e-6, "{v}: 8160 meant (the upright stays 8)");
}

/// Ruling 1, item 4, and N-164, 2: where the trade does not hold, the closing side keeps what it
/// had and the receipt says what is known to hold it. Typed 30 along and 40 up from the origin,
/// then a click on a fixed line through the origin, and Return: the closing side's direction is
/// held by the point on the line, so leaving out the 30 would leave the chain a freedom; the
/// receipt names that tie, not the lengths.
#[test]
fn where_the_trade_does_not_hold_the_receipt_says_what_holds_the_closing_side() {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let line = doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At([0., -50.]), b: SketchPoint::At([0., 100.]) }).unwrap();
    let g = doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&doc, id).unwrap();
    let points: Vec<u32> = g.points.iter().filter(|(p, _)| !sk.is_datum_point(*p)).map(|(p, _)| *p).collect();
    for p in points { doc.sketch_constrain(id, Constraint::Fix(p)).unwrap(); }
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    assert_eq!(d.place([0., 0.], 0.1, place), Effect::Preview);
    d.hover([6., 0.]);
    assert_eq!(d.typed("30"), Effect::Preview);
    d.hover([30., 6.]);
    assert_eq!(d.typed("40"), Effect::Preview);
    assert_eq!(d.place_tied([0., 40.], 0.1, place, vec![SketchTie::Curve(line)]), Effect::Preview);
    let effect = d.close();
    let receipt = d.commit(&mut doc, id, effect);
    assert_eq!(receipt, "Outline added: 2 horizontal, 1 vertical, 1 coincident, 2 length dimension, 1 coincident with the origin. \
        The closing side is already held, its last corner tied to Line 1, and was given no direction");
    assert_eq!(doc.sketch_state(id).unwrap().freedom, 0);
}

/// N-168, 1: a clicked chain closed within two degrees of an axis, by a click on the first
/// corner or by Return. Generated from the lists that define the class: the side before the last
/// corner (clicked square; clicked at 45, 20, 10 and 3 degrees to the closing axis; a short one
/// at 45 that the move would pass; typed; parallel to the closing axis; an arc; square, with the
/// last corner tied to a fixed line; square already to the model's smallest length), by the
/// close, by the closing axis (as drawn, and turned a quarter), by the start (free, the origin).
/// The closing side is drawn 1 mm off the axis over 40 (1.43 degrees). It is squared only where
/// the last corner moves alone along a clicked line not parallel to the axis, tied to nothing,
/// by no more than the closing side's length times tan 2 degrees. N-169 adds the tool (every
/// tool that closes a chain on its first corner, read from the code), a chain of one arc and
/// its closing side (a D), and a clicked square side before whose last corner is a hair off
/// the axis: 0.0003 mm (a move that reads as 0 mm, made and not said) and 0.001 mm (said), on
/// a closing side of 40 and of 100.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Before {
    ClickedSquare,
    Clicked(f64),
    Short45,
    Typed,
    Parallel,
    Arc,
    OneArc,
    Tied,
    SquareAlready,
    /// The last corner this far off the axis, the closing side this long.
    Hair(f64, f64),
}

const BEFORES: [Before; 16] = [Before::ClickedSquare, Before::Clicked(45.), Before::Clicked(20.), Before::Clicked(10.), Before::Clicked(3.),
    Before::Short45, Before::Typed, Before::Parallel, Before::Arc, Before::OneArc, Before::Tied, Before::SquareAlready,
    Before::Hair(0.0003, 40.), Before::Hair(0.001, 40.), Before::Hair(0.0003, 100.), Before::Hair(0.001, 100.)];

/// Every sketch tool: a tool added later does not compile here until it is listed.
fn every_tool() -> Vec<SketchTool> {
    use SketchTool as S;
    let all = [S::Line, S::Rectangle, S::Circle, S::Centreline, S::Slot, S::Path, S::Pick, S::Dimension, S::CentreRectangle, S::Trim, S::Point];
    for t in all {
        match t { S::Line | S::Rectangle | S::Circle | S::Centreline | S::Slot | S::Path | S::Pick | S::Dimension | S::CentreRectangle | S::Trim | S::Point => {} }
    }
    all.to_vec()
}

/// Whether the tool closes a chain with a click on its first corner, driven: three corners
/// clicked and then the first, the last click giving an outline or a path that ends where it
/// began. The table's tools are these, and the code's list (`closes_on_first_corner`) must
/// agree, so that a tool that learns to close later is in the table or the table fails.
fn closes_by_its_click(tool: SketchTool) -> bool {
    let mut d = Drawing::default();
    d.choose(tool);
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    for p in [[0., 0.], [30., 0.], [30., 40.]] {
        if d.place(p, 0.1, place) != Effect::Preview { return false; }
    }
    match d.place([0., 0.], 0.1, place) {
        Effect::Add(Outline::Path { start, .. }) => start == [0., 0.],
        Effect::Path { start, segments } => matches!(segments.last(), Some(Segment::Line { to }) if *to == start),
        _ => false,
    }
}

/// The tools of the table, from the code.
fn closing_tools() -> Vec<SketchTool> {
    every_tool().into_iter().filter(|&t| {
        let mut d = Drawing::default();
        d.choose(t);
        assert_eq!(d.closes_on_first_corner(), closes_by_its_click(t), "{t:?}");
        d.closes_on_first_corner()
    }).collect()
}

/// Whether Return closes the tool's chain (the Line's outline); the Path's Return keeps the path
/// open, which the table asserts.
fn closes_by_return(tool: SketchTool) -> bool {
    let mut d = Drawing::default();
    d.choose(tool);
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    for p in [[0., 0.], [30., 0.], [30., 40.]] { d.place(p, 0.1, place); }
    matches!(d.close(), Effect::Add(Outline::Path { .. }))
}

/// The end points of the sketch's curves, but the one given (a line a corner is tied to).
fn saved_ends(doc: &Document, id: ItemId, but: Option<u32>) -> Vec<P2> {
    let g = doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(doc, id).unwrap();
    let at = |k: u32| g.points.iter().find(|r| r.0 == k).unwrap().1;
    let mut out: Vec<P2> = Vec::new();
    for (cid, c) in &g.curves {
        if Some(*cid) == but || sk.datum_axis(*cid).is_some() { continue; }
        let Some((a, b)) = c.ends() else { continue };
        for p in [at(a), at(b)] {
            if !out.iter().any(|q| distance(*q, p) < 1e-9) { out.push(p); }
        }
    }
    out
}

/// The same places, in any order, to 0.000001 mm.
fn same_places(got: &[P2], want: &[P2]) -> bool {
    got.len() == want.len() && want.iter().all(|w| got.iter().any(|g| distance(*g, *w) < 1e-6))
}

fn turn(p: P2) -> P2 {
    [-p[1], p[0]]
}

/// The chain as drawn, from `s` (closing side vertical): the corners before the last, the last
/// corner, and where a squared close puts it by hand (none where it is not squared).
fn chain_before(s: P2, before: Before) -> (Vec<P2>, P2, Option<P2>) {
    let at = |x: f64, y: f64| [s[0] + x, s[1] + y];
    // The squared place: on the closing axis through the first corner, 40 above it.
    let p = at(0., 40.);
    let along = |degrees: f64, back: f64| {
        // The side before, at `degrees` to the closing axis, reaching the last corner 1 mm off it.
        let u = [-degrees.to_radians().sin(), degrees.to_radians().cos()];
        let t = 1. / degrees.to_radians().sin();
        let last = [p[0] + t * u[0], p[1] + t * u[1]];
        let c2 = [last[0] - (t + back) * u[0], last[1] - (t + back) * u[1]];
        (c2, last, t)
    };
    let bound = |last: P2| (last[0] - s[0]).hypot(last[1] - s[1]) * 2f64.to_radians().tan();
    match before {
        Before::OneArc => (vec![s], at(-1., 40.), None),
        Before::Hair(off, h) => (vec![s, at(30., 0.), at(30., h)], at(-off, h), Some(at(0., h))),
        Before::ClickedSquare | Before::Typed | Before::Tied | Before::Arc => {
            let last = at(-1., 40.);
            (vec![s, at(30., 0.), at(30., 40.)], last, (before == Before::ClickedSquare).then_some(p))
        }
        Before::Clicked(degrees) => {
            let (c2, last, t) = along(degrees, 20.);
            // By hand: the move is 1 / sin(degrees); within the bound at 45 only.
            assert_eq!(t <= bound(last), degrees == 45., "{degrees}");
            (vec![s, at(30., 0.), c2], last, (t <= bound(last)).then_some(p))
        }
        Before::Short45 => {
            // The side before is 0.5 mm long: the move (1.41 mm) would pass its start.
            let (c2, last, t) = along(45., -(1. / 45f64.to_radians().sin()) + 0.5);
            assert!(t <= bound(last));
            (vec![s, at(30., 0.), c2], last, None)
        }
        // Review Z's: (-70, -30) (-40, -30) (-69, -20) (-69, 10), where the first corner was moved.
        Before::Parallel => (vec![s, at(30., 0.), at(1., 10.)], at(1., 40.), None),
        Before::SquareAlready => (vec![s, at(30., 0.), at(30., 40.)], at(4e-7, 40.), Some(at(4e-7, 40.))),
    }
}

/// Draw the clicked chain and close it; for a click on the first corner, also what its cue said
/// with the pointer there: the closing side it drew (from, axis) and its words.
fn draw_clicked(doc: &mut Document, id: ItemId, tool: SketchTool, corners: &[P2], last: P2, before: Before, close: Close, tie: Option<u32>) -> (String, Option<(P2, Option<Axis>, String)>) {
    let mut d = Drawing::default();
    d.choose(tool);
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    for &p in corners {
        assert_eq!(d.place(p, 0.1, place), Effect::Preview, "{p:?}");
    }
    let from = *corners.last().unwrap();
    match before {
        Before::Typed => {
            let l = distance(from, last);
            d.hover([from[0] + (last[0] - from[0]) * 6. / l, from[1] + (last[1] - from[1]) * 6. / l]);
            assert_eq!(d.typed(&crate::fields::show_number(l)), Effect::Preview);
            assert!(distance(*d.corners.last().unwrap(), last) < 1e-12, "{:?}", d.corners);
        }
        Before::Arc | Before::OneArc => {
            // Through a point 5 mm off the chord's middle: not tangent to the side before it.
            let mid = [(from[0] + last[0]) / 2., (from[1] + last[1]) / 2.];
            let l = distance(from, last);
            let off = [-(last[1] - from[1]) * 5. / l, (last[0] - from[0]) * 5. / l];
            d.arc();
            assert_eq!(d.place(last, 0.1, place), Effect::Preview);
            assert_eq!(d.place([mid[0] + off[0], mid[1] + off[1]], 0.1, place), Effect::Preview);
        }
        _ => assert_eq!(d.place_tied(last, 0.1, place, tie.map(SketchTie::Curve).into_iter().collect()), Effect::Preview),
    }
    let mut cue = None;
    let effect = match close {
        Close::Return => d.close(),
        Close::Click => {
            d.hover(corners[0]);
            let Some(super::super::next::Next::Line(line)) = d.next_line("", false) else { panic!("no closing side cued") };
            assert_eq!(line.to, corners[0]);
            cue = Some((line.from, line.axis, d.status()));
            d.place(corners[0], 0.1, place)
        }
        Close::TypedBack => unreachable!(),
    };
    (d.commit(doc, id, effect), cue)
}

/// The direction the saved file gives the side from `p` to `q`, if any.
fn direction_on(doc: &Document, id: ItemId, p: P2, q: P2) -> Option<Axis> {
    let g = doc.sketch_geometry(id).unwrap();
    let at = |k: u32| g.points.iter().find(|r| r.0 == k).unwrap().1;
    let near = |a: P2, b: P2| distance(a, b) < 1e-6;
    let curve = g.curves.iter().find_map(|(cid, c)| {
        let (a, b) = c.ends()?;
        ((near(at(a), p) && near(at(b), q)) || (near(at(a), q) && near(at(b), p))).then_some(*cid)
    })?;
    g.constraints.iter().find_map(|(_, c)| match *c {
        Constraint::Horizontal(k) if k == curve => Some(Axis::Horizontal),
        Constraint::Vertical(k) if k == curve => Some(Axis::Vertical),
        _ => None,
    })
}

#[test]
fn a_close_is_squared_only_by_moving_its_last_corner_alone_and_a_little() {
    let mut cells = 0;
    let mut failures = Vec::new();
    let n = crate::fields::show_number;
    let tools = closing_tools();
    assert_eq!(tools, [SketchTool::Line, SketchTool::Path]);
    for tool in tools {
        let closes: &[Close] = if closes_by_return(tool) { &[Close::Click, Close::Return] } else { &[Close::Click] };
        for before in BEFORES {
            // The Path reads no Size field: it has no typed side.
            if tool == SketchTool::Path && before == Before::Typed { continue; }
            for &close in closes {
                for turned in [false, true] {
                    for start in [[-70., -30.], [0., 0.]] {
                        cells += 1;
                        let cell = format!("{tool:?}, {before:?}, {close:?}, {}, from {start:?}", if turned { "turned" } else { "as drawn" });
                        let at = |p: P2| if turned { turn(p) } else { p };
                        let (corners, last, squared) = chain_before(start, before);
                        let (corners, last, squared): (Vec<P2>, P2, Option<P2>) = (corners.iter().map(|&p| at(p)).collect(), at(last), squared.map(at));
                        let mut doc = Document::new();
                        let id = doc.add_sketch(Plane::Xy);
                        // A fixed line through the last corner, across the side before it.
                        let tie = (before == Before::Tied).then(|| {
                            let q = *corners.last().unwrap();
                            let d = [last[1] - q[1], q[0] - last[0]];
                            let line = doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At([last[0] - d[0], last[1] - d[1]]), b: SketchPoint::At([last[0] + d[0], last[1] + d[1]]) }).unwrap();
                            let g = doc.sketch_geometry(id).unwrap();
                            let sk = crate::features::sketch(&doc, id).unwrap();
                            let points: Vec<u32> = g.points.iter().filter(|(p, _)| !sk.is_datum_point(*p)).map(|(p, _)| *p).collect();
                            for p in points { doc.sketch_constrain(id, Constraint::Fix(p)).unwrap(); }
                            line
                        });
                        let (receipt, cue) = draw_clicked(&mut doc, id, tool, &corners, last, before, close, tie);
                        let added = if tool == SketchTool::Path { "Path added" } else { "Outline added" };
                        if !receipt.starts_with(added) && !receipt.starts_with("Added closed outline") {
                            failures.push(format!("{cell}: {receipt}"));
                            continue;
                        }
                        let doc = saved(&doc);
                        let made_last = squared.unwrap_or(last);
                        let mut want = corners.clone();
                        want.push(made_last);
                        // (ii) every corner but the last is where it was clicked; the last where the
                        // close puts it.
                        let got = saved_ends(&doc, id, tie);
                        if !same_places(&got, &want) {
                            failures.push(format!("{cell}: saved {got:?}, want {want:?}; {receipt}"));
                            continue;
                        }
                        let axis = if turned { Axis::Horizontal } else { Axis::Vertical };
                        let word = |axis| if axis == Axis::Vertical { "vertical" } else { "horizontal" };
                        // (iii) the closing side's relation: a direction where it was squared.
                        let made = direction_on(&doc, id, made_last, corners[0]);
                        if made != squared.map(|_| axis) {
                            failures.push(format!("{cell}: the closing side saved with {made:?}, want {:?}; {receipt}", squared.map(|_| axis)));
                        }
                        // (i) the closing click's cue: from the stored last corner, with the direction
                        // the file holds, as long as the side saved.
                        if let Some((from, cued, words)) = &cue {
                            let length = n(distance(made_last, corners[0]));
                            let named = if squared.is_some() { word(axis) } else { "degrees" };
                            if distance(*from, made_last) > 1e-6 || *cued != made || !words.starts_with(&format!("Segment {length} mm")) || !words.contains(named) {
                                failures.push(format!("{cell}: the closing cue drew from {from:?} along {cued:?} and said {words:?}; saved from {made_last:?} with {made:?}"));
                            }
                        }
                        // A close by Return says what no cue said: a move that reads as more than
                        // nothing, or the side left as drawn, 1 mm across the axis (by hand,
                        // atan(1 / its run along it)). A move that reads 0 mm is made and not said.
                        let sentence = match (close, squared) {
                            (Close::Click, _) => None,
                            (Close::Return, Some(p)) if n(distance(p, last)) != "0" => Some(format!(". The last corner moved {} mm to ({}, {}) so that the closing side is {}", n(distance(p, last)), n(p[0]), n(p[1]), word(axis))),
                            (Close::Return, Some(_)) => None,
                            (Close::Return, None) => Some(format!(". The closing side is {} degrees off {} and was not squared", n(1f64.atan2((distance(last, corners[0]).powi(2) - 1.).sqrt()).to_degrees()), word(axis))),
                            (Close::TypedBack, _) => unreachable!(),
                        };
                        let said = receipt.find(". The last corner moved").or_else(|| receipt.find(". The closing side is")).map(|k| receipt[k..].to_owned());
                        if said != sentence {
                            failures.push(format!("{cell}: the receipt said {said:?}; want {sentence:?}"));
                        }
                    }
                }
            }
        }
    }
    // The Line: 16 sides before x 2 closes x 2 axes x 2 starts; the Path: 15 (no typed side) x
    // its click x 2 x 2.
    assert_eq!(cells, 16 * 2 * 2 * 2 + 15 * 2 * 2);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// N-168, 1, through the window's own click: the closing click's cue says the side as the close
/// makes it, draws it from there, and the saved file has it so. Each as drawn and turned a
/// quarter. Review AF's two: a free start, (-70, -30) (-40, -30) (-40, 10) (-71, 10), where
/// `main` moved both the first and the last corner to x = -70.5, and from the origin, (0, 0)
/// (30, 0) (30, 40) (-1, 40): the last corner moves 1 mm. Review Z's F1: the side before typed
/// (31 to the left from (-40, 10), and from (30, 40) after the origin), where every corner was
/// moved; the side before parallel to the closing axis, (-70, -30) (-40, -30) (-69, -20)
/// (-69, 10), where the first corner was saved at -69.333; and F2, (0, 0) (30, 0) (2, 20)
/// (1, 40), where the last corner was moved 20 mm to (0, 60). These four are not squared: the
/// cue says the side's angle, and the file holds every corner where it was drawn. Review Z's
/// seventh read, F2: AF's chain drawn with the Path tool, whose cue said "vertical" and whose
/// file had the first and the last corner at x = -70.5 (N-169, 2). N-170: a last corner
/// 0.001 mm off the axis over 100 is moved and the move said; 0.0003 mm off, it is moved and
/// not said (it reads 0 mm).
#[test]
fn the_closing_click_s_cue_says_where_the_last_corner_goes_and_the_file_has_it_there() {
    use super::super::stay_tests::{click, cue, drawing, hover, open, press, return_in_field, type_in};
    use crate::Command;
    struct Case { name: &'static str, tool: SketchTool, clicks: Vec<P2>, typed: Option<(P2, &'static str, P2)>, moved: Option<P2> }
    let line = SketchTool::Line;
    let cases = [
        Case { name: "AF, free start", tool: line, clicks: vec![[-70., -30.], [-40., -30.], [-40., 10.], [-71., 10.]], typed: None, moved: Some([-70., 10.]) },
        Case { name: "AF, from the origin", tool: line, clicks: vec![[0., 0.], [30., 0.], [30., 40.], [-1., 40.]], typed: None, moved: Some([0., 40.]) },
        Case { name: "Z F1, typed", tool: line, clicks: vec![[-70., -30.], [-40., -30.], [-40., 10.]], typed: Some(([-55., 10.], "31", [-71., 10.])), moved: None },
        Case { name: "Z F1, typed from the origin", tool: line, clicks: vec![[0., 0.], [30., 0.], [30., 40.]], typed: Some(([15., 40.], "31", [-1., 40.])), moved: None },
        Case { name: "Z F1, parallel", tool: line, clicks: vec![[-70., -30.], [-40., -30.], [-69., -20.], [-69., 10.]], typed: None, moved: None },
        Case { name: "Z F2, 3 degrees", tool: line, clicks: vec![[0., 0.], [30., 0.], [2., 20.], [1., 40.]], typed: None, moved: None },
        Case { name: "Z7 F2, the Path tool", tool: SketchTool::Path, clicks: vec![[-70., -30.], [-40., -30.], [-40., 10.], [-71., 10.]], typed: None, moved: Some([-70., 10.]) },
        Case { name: "0.001 off over 100", tool: line, clicks: vec![[0., 0.], [30., 0.], [30., 100.], [-0.001, 100.]], typed: None, moved: Some([0., 100.]) },
        Case { name: "0.0003 off over 100", tool: line, clicks: vec![[0., 0.], [30., 0.], [30., 100.], [-0.0003, 100.]], typed: None, moved: Some([0., 100.]) },
    ];
    let mut failures = Vec::new();
    let mut cells = 0;
    let n = crate::fields::show_number;
    for case in &cases {
        for turned in [false, true] {
            cells += 1;
            let cell = format!("{}, {}", case.name, if turned { "turned" } else { "as drawn" });
            let turn = |p: P2| if turned { [-p[1], p[0]] } else { p };
            let (mut cx, mut app, id) = open();
            if case.tool != SketchTool::Line {
                assert!(app.command(&mut cx, Command::Sketch(crate::features::SketchCommand::Tool(case.tool))));
            }
            for &p in &case.clicks { click(&mut cx, &mut app, turn(p)); }
            let mut drawn: Vec<P2> = case.clicks.iter().map(|&p| turn(p)).collect();
            if let Some((toward, text, to)) = case.typed {
                hover(&mut cx, &mut app, turn(toward));
                type_in(&mut cx, &mut app, text);
                return_in_field(&mut cx, &mut app, text);
                drawn.push(turn(to));
            }
            let first = drawn[0];
            let last = *drawn.last().unwrap();
            hover(&mut cx, &mut app, [first[0] + 7., first[1] + 9.]);
            hover(&mut cx, &mut app, first);
            let said = cue(&cx, &app);
            let made_last = case.moved.map_or(last, turn);
            // The preview's sides, each from its start to its end.
            let ends: Vec<(P2, P2)> = drawing(&app).preview().outlines.into_iter().flat_map(|o| match o {
                solid_engine::Outline::Path { start, segments } => segments.iter().scan(start, |at, s| {
                    let to = match *s { Segment::Line { to } | Segment::Arc { to, .. } => to };
                    Some((std::mem::replace(at, to), to))
                }).collect::<Vec<_>>(),
                _ => Vec::new(),
            }).collect();
            let direction = if turned { "horizontal" } else { "vertical" };
            let before = drawn[drawn.len() - 2];
            let what = if case.tool == SketchTool::Path { "A click here closes the path" } else { "A click here closes the outline" };
            let shown = n(distance(last, made_last));
            let good_cue = said.end == Some(first) && ends.contains(&(before, made_last)) && ends.contains(&(made_last, first)) && said.status.contains(what) && match case.moved {
                // A move that reads 0 mm is made and not said (N-170).
                Some(_) if shown == "0" => !said.status.contains("moves") && said.status.contains(direction) && !ends.iter().any(|&(a, b)| a == last || b == last),
                Some(_) => said.status.contains(&format!("moves the last corner {shown} mm to ({}, {})", n(made_last[0]), n(made_last[1])))
                    && said.status.contains(direction) && !ends.iter().any(|&(a, b)| a == last || b == last),
                None => !said.status.contains("moves") && !said.status.contains(direction) && said.status.contains("degrees"),
            };
            if !good_cue {
                failures.push(format!("{cell}: the cue said {:?}, drew {ends:?}; want the closing side from {made_last:?}", said.status));
            }
            let done = press(&mut cx, &mut app, first, false);
            let place = crate::tests::temp_place::TempPlace::new(&format!("close-cue-{cells}"));
            let path = place.join("close.solid");
            app.s.path = Some(path.clone());
            assert!(app.command(&mut cx, Command::Save));
            crate::tests::wait_for_file(&mut cx, &mut app);
            let saved = Document::open(&path).unwrap();
            let got = saved_ends(&saved, id, None);
            let mut want = drawn.clone();
            *want.last_mut().unwrap() = made_last;
            let axis = case.moved.map(|_| if turned { Axis::Horizontal } else { Axis::Vertical });
            let made = direction_on(&saved, id, made_last, first);
            if !same_places(&got, &want) || made != axis {
                failures.push(format!("{cell}: saved {got:?} with {made:?} on the closing side, want {want:?} with {axis:?}; {done}"));
            }
        }
    }
    assert_eq!(cells, 18);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// N-169, 3 and N-170 (c): a close whose last corner cannot be moved alone (the side before it
/// typed) is square already where the closing side's angle off its axis, or the last corner's
/// distance from it, reads as nothing at the digits the cue and the receipt say them in. The
/// direction is kept and the length that gives way takes up the hair, named with the value
/// typed; outside that band the side is left as drawn and said in degrees. Review Z's seventh
/// read, F3: the rectangle typed 20, 10 and a hair over 20 back, and the shaft with its last step
/// a hair over 12; each closed by Return and by a click on the first corner, and each with the
/// designer's edit after it (the first length +2). By the saved file: the closing side keeps its
/// direction inside the band, before and after the edit; no sentence says a difference that
/// reads as nothing.
#[test]
fn square_already_is_square_as_the_words_show_it() {
    struct Case { name: &'static str, segments: Vec<Typed>, inside: bool, not_squared: &'static str }
    let rect = |x: f64| vec![t(0., 20.), t(90., 10.), t(180., x)];
    let shaft = |y: f64| vec![t(90., 10.), t(0., 30.), t(90., 5.), t(0., 40.), t(270., 3.), t(0., 25.), t(270., y)];
    let cases = [
        Case { name: "rectangle 20.00001", segments: rect(20.00001), inside: true, not_squared: "" },
        Case { name: "rectangle 20.0001", segments: rect(20.0001), inside: true, not_squared: "" },
        Case { name: "rectangle 20.001", segments: rect(20.001), inside: false, not_squared: ". The closing side is 0.006 degrees off vertical and was not squared" },
        Case { name: "shaft 12.0001", segments: shaft(12.0001), inside: true, not_squared: "" },
        Case { name: "shaft 12.001", segments: shaft(12.001), inside: false, not_squared: ". The closing side is 0.001 degrees off horizontal and was not squared" },
    ];
    let mut failures = Vec::new();
    let mut cells = 0;
    for case in &cases {
        let segments = &case.segments;
        let across = closing_across(segments);
        let (axis, word) = if across == 0 { (Axis::Vertical, "vertical") } else { (Axis::Horizontal, "horizontal") };
        let j = traded(segments);
        for close in [Close::Return, Close::Click] {
            cells += 1;
            let cell = format!("{}, {close:?}", case.name);
            // Drawn as `draw` does, with the closing click's cue read first.
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let mut d = Drawing::default();
            d.set_reach(8. / 3.29, false);
            let place = Placement { point: None, free: false };
            assert_eq!(d.place([0., 0.], 0.1, place), Effect::Preview);
            let mut corner = [0., 0.];
            for s in segments {
                let u = unit(s.degrees);
                d.hover([corner[0] + 6. * u[0], corner[1] + 6. * u[1]]);
                assert_eq!(d.typed(&s.length.to_string()), Effect::Preview);
                corner = *d.corners.last().unwrap();
            }
            let effect = match close {
                Close::Return => {
                    let l = corner[0].hypot(corner[1]);
                    d.hover([corner[0] * (1. - 6. / l), corner[1] * (1. - 6. / l)]);
                    d.close()
                }
                _ => {
                    d.hover([0., 0.]);
                    let Some(super::super::next::Next::Line(line)) = d.next_line("", false) else { panic!("no closing side cued") };
                    let words = d.status();
                    let good = if case.inside { line.axis == Some(axis) && words.contains(word) } else { line.axis.is_none() && words.contains("degrees") && !words.contains(word) };
                    if !good || words.contains(" 0 degrees") || words.contains("at 0 degrees") {
                        failures.push(format!("{cell}: the cue drew along {:?} and said {words:?}", line.axis));
                    }
                    d.place([0., 0.], 0.1, place)
                }
            };
            let receipt = d.commit(&mut doc, id, effect);
            let note = format!(". The length of Line {}, {} mm, follows from the close and was not added", j + 1, crate::fields::full_number(segments[j].length));
            let want_end = match (case.inside, close) {
                (true, _) => note.clone(),
                (false, Close::Return) => case.not_squared.to_owned(),
                (false, _) => String::new(),
            };
            if !receipt.ends_with(&want_end) || receipt.contains(" 0 degrees") || receipt.contains(" 0 mm")
                || (want_end.is_empty() && (receipt.contains(". The") || receipt.contains("follows from"))) {
                failures.push(format!("{cell}: receipt {receipt:?}, want it to end {want_end:?}"));
            }
            // As closed, then the first length +2 (20 -> 22, 10 -> 12).
            for changed in [None, Some(0)] {
                let mut doc = saved(&doc);
                let cell = format!("{cell}, {}", if changed.is_some() { "the first length +2" } else { "as closed" });
                // By hand: inside the band, the length that gives way makes the close square;
                // outside, every typed length holds.
                let want = if case.inside { corners(segments, j, changed) } else {
                    let mut p = [0., 0.];
                    let mut out = vec![p];
                    for (k, s) in segments.iter().enumerate() {
                        let l = s.length + if changed == Some(k) { 2. } else { 0. };
                        let u = unit(s.degrees);
                        p = [p[0] + l * u[0], p[1] + l * u[1]];
                        out.push(p);
                    }
                    out
                };
                if let Some(k) = changed {
                    let (cid, v) = length_on(&doc, id, want[k], [want[k][0] + segments[k].length * unit(segments[k].degrees)[0], want[k][1] + segments[k].length * unit(segments[k].degrees)[1]]).expect("the first length");
                    doc.sketch_set_dimension(id, cid, v + 2.).unwrap();
                    doc = saved(&doc);
                }
                let got = outline_corners(&doc, id);
                let made = direction_on(&doc, id, *want.last().unwrap(), want[0]);
                let freedom = doc.sketch_state(id).unwrap().freedom;
                let want_axis = case.inside.then_some(axis);
                if !same_corners(&got, &want) || made != want_axis || freedom != 0 {
                    failures.push(format!("{cell}: corners {got:?} with {made:?} on the closing side, freedom {freedom}; want {want:?} with {want_axis:?}, freedom 0"));
                }
            }
        }
    }
    assert_eq!(cells, 10);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// N-169, 3: "1 degree", not "1 degrees"; an angle as the cue and the receipt round it.
#[test]
fn one_degree_is_said_as_one() {
    use super::relations::degrees_words;
    assert_eq!(degrees_words(1.), "1 degree");
    assert_eq!(degrees_words(-1.), "-1 degree");
    assert_eq!(degrees_words(0.99999), "1 degree");
    assert_eq!(degrees_words(1.432), "1.432 degrees");
    assert_eq!(degrees_words(-91.432), "-91.432 degrees");
}
