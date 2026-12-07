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

/// The corners by hand: the typed lengths (one changed), the last typed length not parallel to
/// the closing side taken as what makes the close square.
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

/// Ruling 1's choice by hand: the last segment not parallel to the closing side.
fn traded(segments: &[Typed]) -> usize {
    let across = closing_across(segments);
    (0..segments.len()).rev().find(|&k| unit(segments[k].degrees)[across].abs() > 1e-9).unwrap()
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
                // Every chain here ends with the side that gives way: the last typed length.
                assert_eq!(j, segments.len() - 1, "{cell}");
                let typed_lengths = segments.len() - 1;
                let note = format!("The last length, {} mm, follows from the close and was not added", crate::fields::show_number(segments[j].length));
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
        The last length, 12 mm, follows from the close and was not added");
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
        The last length, 8 mm, follows from the close and was not added");
    // Length 1, 60 to 70: the back stays vertical and the top is 18.
    let mut doc = saved(&doc);
    let (cid, _) = length_on(&doc, id, [0., 0.], [60., 0.]).unwrap();
    doc.sketch_set_dimension(id, cid, 70.).unwrap();
    let mut doc = saved(&doc);
    assert!(same_corners(&outline_corners(&doc, id), &[[0., 0.], [70., 0.], [70., 8.], [18., 8.], [18., 40.], [0., 40.]]));
    assert!((built_volume(&mut doc, id, Solid::Extrude, 0) - 10. * (70. * 8. + 18. * 32.)).abs() < 1e-6);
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

/// Ruling 1b. A clicked chain, every corner on the grid but the last, closed within two degrees
/// of an axis by a click on the first corner or by Return: the last corner alone moves, to where
/// the closing side's axis through the first corner meets the side before it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Last {
    /// Free: moved.
    Free,
    /// On a fixed line: not moved, and the closing side is not squared.
    Tied,
}

struct Clicked {
    name: &'static str,
    corners: Vec<P2>,
    /// Where the last corner goes, by hand.
    last: P2,
}

fn clicked() -> Vec<Clicked> {
    vec![
        // Review AF on `sketch10`: both corners went to x = -70.5.
        Clicked { name: "review AF's, free start", corners: vec![[-70., -30.], [-40., -30.], [-40., 10.], [-71., 10.]], last: [-70., 10.] },
        // Review AF: from the origin, the last corner moved 1.0 mm.
        Clicked { name: "review AF's, from the origin", corners: vec![[0., 0.], [30., 0.], [30., 40.], [-1., 40.]], last: [0., 40.] },
        // The side before is not square: the last corner goes along it.
        Clicked { name: "a slanted side before", corners: vec![[0., 0.], [30., 0.], [30., 40.], [-1., 45.]], last: [0., 40. + 5. * 30. / 31.] },
        // Square already: nothing moves.
        Clicked { name: "square already", corners: vec![[0., 0.], [30., 0.], [30., 40.], [0., 40.]], last: [0., 40.] },
    ]
}

fn turn(p: P2) -> P2 {
    [-p[1], p[0]]
}

/// Draw the clicked chain and close it; for a click on the first corner, also what its cue said
/// with the pointer there: the closing side it drew (from, axis) and its words.
fn draw_clicked(doc: &mut Document, id: ItemId, corners: &[P2], close: Close, tie: Option<u32>) -> (String, Option<(P2, Option<Axis>, String)>) {
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    for (k, &p) in corners.iter().enumerate() {
        let on = if k + 1 == corners.len() { tie.map(SketchTie::Curve).into_iter().collect() } else { vec![] };
        assert_eq!(d.place_tied(p, 0.1, place, on), Effect::Preview, "{p:?}");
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

#[test]
fn a_squared_close_moves_the_last_corner_alone_and_every_other_stays_where_its_cue_drew_it() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for chain in clicked() {
        for turned in [false, true] {
            for close in [Close::Click, Close::Return] {
                for last in [Last::Free, Last::Tied] {
                    cells += 1;
                    let at = |p: P2| if turned { turn(p) } else { p };
                    let corners: Vec<P2> = chain.corners.iter().map(|&p| at(p)).collect();
                    let cell = format!("{}, {}, {close:?}, last corner {last:?}", chain.name, if turned { "turned" } else { "as drawn" });
                    let mut doc = Document::new();
                    let id = doc.add_sketch(Plane::Xy);
                    // A fixed line through the last corner as clicked, across the side before it.
                    let p = *corners.last().unwrap();
                    let q = corners[corners.len() - 2];
                    let tie = (last == Last::Tied).then(|| {
                        let d = [p[1] - q[1], q[0] - p[0]];
                        let line = doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At([p[0] - d[0], p[1] - d[1]]), b: SketchPoint::At([p[0] + d[0], p[1] + d[1]]) }).unwrap();
                        let g = doc.sketch_geometry(id).unwrap();
                        let sk = crate::features::sketch(&doc, id).unwrap();
                        let points: Vec<u32> = g.points.iter().filter(|(p, _)| !sk.is_datum_point(*p)).map(|(p, _)| *p).collect();
                        for p in points { doc.sketch_constrain(id, Constraint::Fix(p)).unwrap(); }
                        line
                    });
                    let (receipt, cue) = draw_clicked(&mut doc, id, &corners, close, tie);
                    let doc = saved(&doc);
                    let got = outline_corners(&doc, id);
                    let mut want = corners.clone();
                    let square_already = chain.last == chain.corners[chain.corners.len() - 1];
                    if last == Last::Free { *want.last_mut().unwrap() = at(chain.last); }
                    let directions = doc.sketch_geometry(id).unwrap().constraints.iter()
                        .filter(|(_, c)| matches!(c, Constraint::Horizontal(_) | Constraint::Vertical(_))).count();
                    // Free: four sides square (three where the side before is slanted). Tied: the
                    // closing side is not squared where it was not square already, and where it
                    // was, the line it is tied to holds its direction (rule 2: not added).
                    let slanted = chain.name.contains("slanted");
                    let want_directions = 4 - usize::from(slanted) - usize::from(last == Last::Tied);
                    if !same_corners(&got, &want) || directions != want_directions {
                        failures.push(format!("{cell}: corners {got:?}, want {want:?}; {directions} directions, want {want_directions}; {receipt}"));
                    }
                    // Closed by Return, the receipt says a move of the last corner, as far as it went
                    // and where to (N-164, 1); no move, or closed by a click, no sentence.
                    let clicked_last = corners[corners.len() - 1];
                    let made_last = *want.last().unwrap();
                    let moved = distance(clicked_last, made_last) > 1e-9;
                    let sentence = (close == Close::Return && moved).then(|| {
                        let n = crate::fields::show_number;
                        let side = if (made_last[0] - want[0][0]).abs() < 1e-9 { "vertical" } else { "horizontal" };
                        format!(". The last corner moved {} mm to ({}, {}) so that the closing side is {side}",
                            n(distance(clicked_last, made_last)), n(made_last[0]), n(made_last[1]))
                    });
                    let said = receipt.find(". The last corner moved").map(|k| receipt[k..].to_owned());
                    if said != sentence {
                        failures.push(format!("{cell}: the receipt said {said:?} of the move; want {sentence:?}"));
                    }
                    // The closing click's cue said the side as it was made: from the saved last
                    // corner, as long, and horizontal or vertical only where it was made so.
                    if let Some((from, axis, words)) = cue {
                        let end = *want.last().unwrap();
                        let length = crate::fields::show_number((end[0] - want[0][0]).hypot(end[1] - want[0][1]));
                        let squared = last == Last::Free || square_already;
                        let along = if (want[0][0] - end[0]).abs() < 1e-9 { Axis::Vertical } else { Axis::Horizontal };
                        let word = match (squared, along) { (false, _) => "degrees", (true, Axis::Vertical) => "vertical", (true, Axis::Horizontal) => "horizontal" };
                        let same = (from[0] - end[0]).abs() < 1e-9 && (from[1] - end[1]).abs() < 1e-9;
                        if !same || axis != squared.then_some(along) || !words.starts_with(&format!("Segment {length} mm")) || !words.contains(word) {
                            failures.push(format!("{cell}: the closing cue drew from {from:?} along {axis:?} and said {words:?}; made from {end:?}, {length} mm"));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cells, 32);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// Ruling 1b through the window's own click: the closing click's cue says where the last corner
/// goes and draws the closing side from there, and the saved file has the corner where the cue
/// said. Review AF's two cases, each as drawn and turned a quarter: a free start, (-70, -30)
/// (-40, -30) (-40, 10) (-71, 10), where `main` moved both the first and the last corner to
/// x = -70.5; and from the origin, (0, 0) (30, 0) (30, 40) (-1, 40), where the last corner moves
/// 1 mm.
#[test]
fn the_closing_click_s_cue_says_where_the_last_corner_goes_and_the_file_has_it_there() {
    use super::super::stay_tests::{click, cue, drawing, hover, open, press};
    use crate::Command;
    let cases: [[P2; 4]; 2] = [[[-70., -30.], [-40., -30.], [-40., 10.], [-71., 10.]], [[0., 0.], [30., 0.], [30., 40.], [-1., 40.]]];
    let mut failures = Vec::new();
    let mut cells = 0;
    for (k, case) in cases.into_iter().enumerate() {
        for turned in [false, true] {
            cells += 1;
            let turn = |p: P2| if turned { [-p[1], p[0]] } else { p };
            let corners: Vec<P2> = case.iter().map(|&p| turn(p)).collect();
            let (mut cx, mut app, id) = open();
            for &p in &corners { click(&mut cx, &mut app, p); }
            hover(&mut cx, &mut app, [corners[0][0] + 7., corners[0][1] + 9.]);
            hover(&mut cx, &mut app, corners[0]);
            let said = cue(&cx, &app);
            // Where the close puts the last corner: on the axis through the first corner, along
            // the side before it.
            let want = turn([case[0][0], case[3][1]]);
            // The preview's sides, each from its start to its end.
            let ends: Vec<(P2, P2)> = drawing(&app).preview().outlines.into_iter().flat_map(|o| match o {
                solid_engine::Outline::Path { start, segments } => segments.iter().scan(start, |at, s| {
                    let to = match *s { Segment::Line { to } | Segment::Arc { to, .. } => to };
                    Some((std::mem::replace(at, to), to))
                }).collect::<Vec<_>>(),
                _ => Vec::new(),
            }).collect();
            let words = format!("moves the last corner 1 mm to ({}, {})", crate::fields::show_number(want[0]), crate::fields::show_number(want[1]));
            let direction = if turned { "horizontal" } else { "vertical" };
            if said.end != Some(corners[0]) || !said.status.contains(&words) || !said.status.contains(direction) || !ends.contains(&(corners[2], want)) || !ends.contains(&(want, corners[0])) || ends.iter().any(|&(a, b)| a == corners[3] || b == corners[3]) {
                failures.push(format!("case {k} turned {turned}: the cue said {:?}, drew {ends:?}; want the last corner at {want:?}", said.status));
            }
            let done = press(&mut cx, &mut app, corners[0], false);
            let place = crate::tests::temp_place::TempPlace::new(&format!("close-cue-{k}-{turned}"));
            let path = place.join("close.solid");
            app.s.path = Some(path.clone());
            assert!(app.command(&mut cx, Command::Save));
            crate::tests::wait_for_file(&mut cx, &mut app);
            let saved = Document::open(&path).unwrap();
            let got = outline_corners(&saved, id);
            let want_all = [corners[0], corners[1], corners[2], want];
            if !same_corners(&got, &want_all) {
                failures.push(format!("case {k} turned {turned}: saved {got:?}, want {want_all:?}; {done}"));
            }
        }
    }
    assert_eq!(cells, 4);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}
