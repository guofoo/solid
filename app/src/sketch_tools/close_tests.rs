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
use solid_model::{Document, ItemId, LooseCurve, RevolveAxis, SketchDatum, SketchPoint, SketchTie};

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
    let (doc, id, receipt, _, _) = draw_read(segments, close);
    (doc, id, receipt)
}

/// The cue of a close, read before it: what the closing side is drawn from, along which axis,
/// and the words.
type CloseCue = (P2, Option<Axis>, String);

/// [`draw`], with the corners as drawn and the cue of the close read before it: with the pointer
/// on the first corner for Return and a click (a click there would close it), and the typed
/// segment's for a typed length that lands there.
fn draw_read(segments: &[Typed], close: Close) -> (Document, ItemId, String, Vec<P2>, CloseCue) {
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
    let drawn = d.corners.clone();
    let l = corner[0].hypot(corner[1]);
    let away = [corner[0] * (1. - 6. / l), corner[1] * (1. - 6. / l)];
    let cue = if close == Close::TypedBack {
        d.hover(away);
        let text = crate::fields::show_number(l);
        let Some(super::super::next::Next::Line(line)) = d.next_line(&text, false) else { panic!("no typed side cued") };
        (line.from, line.axis, super::super::next::words(&line, d.corners.len()))
    } else {
        closing_cue(&mut d, [0., 0.])
    };
    let effect = match close {
        Close::Return => {
            d.hover(away);
            d.close()
        }
        Close::Click => d.place([0., 0.], 0.1, Placement { point: None, free: false }),
        Close::TypedBack => {
            d.hover(away);
            d.typed(&crate::fields::show_number(l))
        }
    };
    let shown = format!("{effect:?}");
    let receipt = d.commit(&mut doc, id, effect);
    assert!(!d.in_progress(), "{segments:?} {close:?}: {shown}: {receipt}");
    (doc, id, receipt, drawn, cue)
}

/// The cue with the pointer on the first corner `first`, where a click closes the chain: the
/// side it draws, from where and along what, and the words. The pointer is left there.
fn closing_cue(d: &mut Drawing, first: P2) -> CloseCue {
    d.hover(first);
    assert!(d.blank_click_closes(), "a click on the first corner closes: {}", d.status());
    let Some(super::super::next::Next::Line(line)) = d.next_line("", false) else { panic!("no closing side cued") };
    assert_eq!(line.to, first);
    (line.from, line.axis, d.status())
}

/// N-172 (3) and (5): one check over a close, from its saved document. `drawn`: the corners in
/// the order drawn; `cue`: the cue with the pointer on the first corner (for a close by Return
/// too: a click there would have closed it by the same function); `by_click`: whether that cue
/// was the act's. (i) Every corner is where it was drawn, to what reads as nothing, but the last
/// corner where the act said it moved (the click's cue drew from where it is saved; Return's
/// receipt says the move to the digit) and a corner that follows a typed length the receipt
/// names. (iii) Wherever the cue named an axis, the saved closing side reads on it, and the
/// document holds its direction or the receipt says it is already held. (iv) No cue and no
/// receipt says a difference that reads as nothing.
fn close_claims(doc: &Document, id: ItemId, drawn: &[P2], cue: &CloseCue, by_click: bool, receipt: &str) -> Vec<String> {
    let n = crate::fields::show_number;
    let mut out = Vec::new();
    let ends = saved_ends(doc, id, None);
    let saved: Vec<P2> = drawn.iter().map(|&p| *ends.iter().min_by(|a, b| distance(**a, p).total_cmp(&distance(**b, p))).unwrap()).collect();
    let named = receipt.find("The length of Line ").and_then(|k| receipt[k + 19..].split(',').next()?.parse::<usize>().ok());
    let last = drawn.len() - 1;
    for (k, (&p, &q)) in drawn.iter().zip(&saved).enumerate() {
        let moved = distance(p, q);
        if reads_as_nothing(moved) { continue; }
        let said = k == last && if by_click { distance(cue.0, q) < 1e-6 } else {
            receipt.contains(&format!("The last corner moved {} mm to ({}, {})", n(moved), n(q[0]), n(q[1])))
        };
        let follows = k > 0 && named.is_some_and(|j| k >= j);
        if !said && !follows {
            out.push(format!("corner {k} drawn at {p:?} is saved at {q:?}, {} mm away, and nothing says so", n(moved)));
        }
    }
    if let Some(axis) = cue.1 {
        let a = if axis == Axis::Vertical { 0 } else { 1 };
        let (first, end) = (saved[0], saved[last]);
        if !reads_as_nothing((end[a] - first[a]).abs()) {
            out.push(format!("the cue named {axis:?} and the saved closing side is {} mm off it", n((end[a] - first[a]).abs())));
        }
        if direction_on(doc, id, end, first) != Some(axis) && !receipt.contains("already held") {
            out.push(format!("the cue named {axis:?}; the document holds no direction on the closing side and the receipt does not say it is held"));
        }
    }
    for words in [cue.2.as_str(), receipt] {
        if words.contains(" 0 mm") || words.contains(" 0 degree") {
            out.push(format!("{words:?} says a difference that reads as nothing"));
        }
    }
    out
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
                let (doc, id, receipt, drawn, cue) = draw_read(&segments, close);
                let doc = saved(&doc);
                // N-172 (5): the one check, on the close as saved.
                failures.extend(close_claims(&doc, id, &drawn, &cue, close != Close::Return, &receipt).into_iter().map(|f| format!("{cell}: {f}")));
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
fn draw_clicked(doc: &mut Document, id: ItemId, tool: SketchTool, corners: &[P2], last: P2, before: Before, close: Close, tie: Option<u32>) -> (String, Option<CloseCue>, Vec<P2>, CloseCue) {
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
    let drawn = d.corners.clone();
    // The cue with the pointer on the first corner, read for Return too (N-172, 5).
    let read = closing_cue(&mut d, corners[0]);
    let effect = match close {
        Close::Return => { d.hover(last); d.close() }
        Close::Click => d.place(corners[0], 0.1, place),
        Close::TypedBack => unreachable!(),
    };
    let cue = (close == Close::Click).then(|| read.clone());
    (d.commit(doc, id, effect), cue, drawn, read)
}

/// The direction the saved file gives the side from `p` to `q`, if any.
fn direction_on(doc: &Document, id: ItemId, p: P2, q: P2) -> Option<Axis> {
    let g = doc.sketch_geometry(id).unwrap();
    let at = |k: u32| g.points.iter().find(|r| r.0 == k).unwrap().1;
    let near = |a: P2, b: P2| distance(a, b) < 1e-6;
    // Every curve between the two (a D's arc shares both ends with its closing line).
    let curves: Vec<u32> = g.curves.iter().filter_map(|(cid, c)| {
        let (a, b) = c.ends()?;
        ((near(at(a), p) && near(at(b), q)) || (near(at(a), q) && near(at(b), p))).then_some(*cid)
    }).collect();
    g.constraints.iter().find_map(|(_, c)| match *c {
        Constraint::Horizontal(k) if curves.contains(&k) => Some(Axis::Horizontal),
        Constraint::Vertical(k) if curves.contains(&k) => Some(Axis::Vertical),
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
                        let (receipt, cue, drawn, read) = draw_clicked(&mut doc, id, tool, &corners, last, before, close, tie);
                        let added = if tool == SketchTool::Path { "Path added" } else { "Outline added" };
                        if !receipt.starts_with(added) && !receipt.starts_with("Added closed outline") {
                            failures.push(format!("{cell}: {receipt}"));
                            continue;
                        }
                        let doc = saved(&doc);
                        // N-172 (5): the one check, on the close as saved.
                        failures.extend(close_claims(&doc, id, &drawn, &read, close == Close::Click, &receipt).into_iter().map(|f| format!("{cell}: {f}")));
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

/// N-169, 3 and N-172 (1, 2): a close whose last corner cannot be moved alone (the side before
/// it typed) is square already where the last corner's distance from the closing axis reads as
/// nothing at the digits the cue and the receipt say it in. The direction is kept and the length
/// that gives way takes up the hair, named with the value typed; outside that band the side is
/// left as drawn and said: in degrees where they read as more than nothing, otherwise in
/// millimetres, and the cue never reads as the axis. Review Z's seventh read, F3: the rectangle
/// typed 20, 10 and a hair over 20 back, and the shaft with its last step a hair over 12; review
/// Z's eighth: 1000, 500, 1000.001, left unsquared as 20, 10, 20.001 is (its angle reads 0
/// degrees, its distance 0.001 mm). Each closed by Return and by a click on the first corner,
/// and each with the designer's edit after it (the first length +2). By the saved file: the
/// closing side keeps its direction inside the band, before and after the edit; the cue word for
/// word; no sentence says a difference that reads as nothing; and N-172's one check.
#[test]
fn square_already_is_square_as_the_words_show_it() {
    struct Case { name: &'static str, segments: Vec<Typed>, inside: bool, cue: &'static str, not_squared: &'static str }
    let rect = |w: f64, h: f64, x: f64| vec![t(0., w), t(90., h), t(180., x)];
    let shaft = |y: f64| vec![t(90., 10.), t(0., 30.), t(90., 5.), t(0., 40.), t(270., 3.), t(0., 25.), t(270., y)];
    let cases = [
        Case { name: "rectangle 20.00001", segments: rect(20., 10., 20.00001), inside: true, cue: "Segment 10 mm, vertical, 4 corners", not_squared: "" },
        Case { name: "rectangle 20.0001", segments: rect(20., 10., 20.0001), inside: true, cue: "Segment 10 mm, vertical, 4 corners", not_squared: "" },
        Case { name: "rectangle 20.001", segments: rect(20., 10., 20.001), inside: false, cue: "Segment 10 mm at -89.994 degrees, 4 corners",
            not_squared: ". The closing side is 0.006 degrees off vertical and was not squared" },
        Case { name: "rectangle 1000.001", segments: rect(1000., 500., 1000.001), inside: false, cue: "Segment 500 mm, 0.001 mm off vertical, 4 corners",
            not_squared: ". The closing side is 0.001 mm off vertical and was not squared" },
        Case { name: "shaft 12.0001", segments: shaft(12.0001), inside: true, cue: "Segment 95 mm, horizontal, 8 corners", not_squared: "" },
        Case { name: "shaft 12.001", segments: shaft(12.001), inside: false, cue: "Segment 95 mm at 179.999 degrees, 8 corners",
            not_squared: ". The closing side is 0.001 degrees off horizontal and was not squared" },
    ];
    let mut failures = Vec::new();
    let mut cells = 0;
    for case in &cases {
        let segments = &case.segments;
        let across = closing_across(segments);
        let axis = if across == 0 { Axis::Vertical } else { Axis::Horizontal };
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
            let drawn = d.corners.clone();
            let read = closing_cue(&mut d, [0., 0.]);
            if read.1 != case.inside.then_some(axis) || read.2 != case.cue {
                failures.push(format!("{cell}: the cue drew along {:?} and said {:?}; want {:?}", read.1, read.2, case.cue));
            }
            let effect = match close {
                Close::Return => {
                    let l = corner[0].hypot(corner[1]);
                    d.hover([corner[0] * (1. - 6. / l), corner[1] * (1. - 6. / l)]);
                    d.close()
                }
                _ => d.place([0., 0.], 0.1, place),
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
            failures.extend(close_claims(&saved(&doc), id, &drawn, &read, close == Close::Click, &receipt).into_iter().map(|f| format!("{cell}: {f}")));
            // As closed, then the first length +2 (20 -> 22, 10 -> 12, 1000 -> 1002).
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
    assert_eq!(cells, 12);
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

/// What holds the last corner of a close a hair off its axis (review Z's eighth read, F1 and
/// F1b; N-172, 4): a clicked square side before (the last corner moves alone, case (b)); a fixed
/// line through it; a fixed point it lies on; one arc and its closing line (a D); an arc as the
/// last side; a parallel side before placed free (Alt); the last corner on the Horizontal axis
/// with the start free a hair above it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold { ClickedSquare, FixedLine, FixedPoint, OneArc, ArcLast, ParallelFree, OnAxis }

const HOLDS: [Hold; 7] = [Hold::ClickedSquare, Hold::FixedLine, Hold::FixedPoint, Hold::OneArc, Hold::ArcLast, Hold::ParallelFree, Hold::OnAxis];

/// A step of a drawing: a click, a click tied to something, a click placed free (Alt), an arc
/// (its end, then a point it passes through).
#[derive(Clone, Copy, Debug)]
enum Step { P(P2), Tied(P2, SketchTie), Free(P2), Arc(P2, P2) }

/// A fixed line from `a` to `b`: its id and the id of its end at `a`.
fn fixed_line(doc: &mut Document, id: ItemId, a: P2, b: P2) -> (u32, u32) {
    let line = doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At(a), b: SketchPoint::At(b) }).unwrap();
    let g = doc.sketch_geometry(id).unwrap();
    let at = |p: u32| g.points.iter().find(|r| r.0 == p).unwrap().1;
    let (p, q) = g.curves.iter().find(|c| c.0 == line).unwrap().1.ends().unwrap();
    for k in [p, q] { doc.sketch_constrain(id, Constraint::Fix(k)).unwrap(); }
    (line, if distance(at(p), a) < 1e-12 { p } else { q })
}

/// Draw `steps` with the Line tool, read the cue with the pointer on the first corner, close by
/// a click there or by Return: the receipt, the corners as drawn, the cue.
fn draw_steps(doc: &mut Document, id: ItemId, steps: &[Step], close: Close) -> (String, Vec<P2>, CloseCue) {
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    for &step in steps {
        let e = match step {
            Step::P(p) => d.place(p, 0.1, place),
            Step::Tied(p, tie) => d.place_tied(p, 0.1, place, vec![tie]),
            Step::Free(p) => d.place(p, 0.1, Placement { point: None, free: true }),
            Step::Arc(end, through) => { d.arc(); assert_eq!(d.place(end, 0.1, place), Effect::Preview); d.place(through, 0.1, place) }
        };
        assert_eq!(e, Effect::Preview, "{step:?}");
    }
    let drawn = d.corners.clone();
    let (first, last) = (drawn[0], *drawn.last().unwrap());
    let read = closing_cue(&mut d, first);
    let effect = match close {
        Close::Click => d.place(first, 0.1, place),
        _ => { d.hover(last); d.close() }
    };
    (d.commit(doc, id, effect), drawn, read)
}

/// Where the engine takes no closed outline from the chain `steps` draws: the cue with the
/// pointer on the first corner promises no close, the act (a click there, or Return) says the
/// engine's words, nothing is added and the chain goes on.
fn no_close(doc: &mut Document, id: ItemId, steps: &[Step], close: Close) -> Vec<String> {
    let mut out = Vec::new();
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    for &step in steps {
        match step {
            Step::P(p) => d.place(p, 0.1, place),
            Step::Tied(p, tie) => d.place_tied(p, 0.1, place, vec![tie]),
            Step::Free(p) => d.place(p, 0.1, Placement { point: None, free: true }),
            Step::Arc(end, through) => { d.arc(); d.place(end, 0.1, place); d.place(through, 0.1, place) }
        };
    }
    let first = d.corners[0];
    let corners = d.corners.len();
    d.hover(first);
    let why = match d.closing_click(first) { Some(Err(why)) => why, other => return vec![format!("the engine takes the close: {other:?}")] };
    if d.blank_click_closes() { out.push(format!("the cue promises a close: {}", d.status())); }
    let effect = match close { Close::Click => d.place(first, 0.1, place), _ => d.close() };
    if effect != Effect::Say(why.clone()) { out.push(format!("the act gave {effect:?}, want it to say {why:?}")); }
    if d.corners.len() != corners { out.push(format!("the chain did not go on: {} corners, had {corners}", d.corners.len())); }
    if !saved_ends(doc, id, None).iter().all(|p| !d.corners.contains(p)) { out.push("a curve of the chain was added".into()); }
    out
}

/// Review Z's probe `rz9_held_hairs`, kept as a test (N-029) and grown into N-172 (4)'s cells:
/// the last corner held a hair off the closing axis, 0.0003 mm and 0.008 mm, on a closing side of
/// 40 mm and of 1000 mm (and the reviewer's 0.0004 on 1000, 0.00087 and 0.00088 on 100), by each
/// [`Hold`], from a free start and from the origin, closed by a click on the first corner and by
/// Return. By N-172 (1): moved alone where it can be (b); otherwise square already only where
/// the distance reads as nothing, else left as drawn, with no direction, and said by the
/// distance where the angle reads as nothing (2). Each cell asserts on the saved document: every
/// corner, the closing side's direction, the cue word for word, the receipt whole; and N-172's
/// one check.
#[test]
fn rz9_held_hairs() {
    let n = crate::fields::show_number;
    let mut cells = 0;
    let mut failures = Vec::new();
    for (l, h) in [(40., 0.0003), (40., 0.008), (1000., 0.0003), (1000., 0.008), (1000., 0.0004), (100., 0.00087), (100., 0.00088)] {
        for hold in HOLDS {
            let starts: &[P2] = if hold == Hold::OnAxis { &[[f64::NAN; 2]] } else { &[[-70., -30.], [0., 0.]] };
            for &s in starts {
                for close in [Close::Click, Close::Return] {
                    cells += 1;
                    let origin = s == [0., 0.];
                    let cell = format!("{hold:?}, {h} off over {l}, {}, {close:?}", if hold == Hold::OnAxis { "start free on the axis's side" } else if origin { "from the origin" } else { "free start" });
                    let at = |x: f64, y: f64| [s[0] + x, s[1] + y];
                    let mut doc = Document::new();
                    let id = doc.add_sketch(Plane::Xy);
                    let last = at(-h, l);
                    let (steps, axis, squared) = match hold {
                        Hold::ClickedSquare => (vec![Step::P(s), Step::P(at(30., 0.)), Step::P(at(30., l)), Step::P(last)], Axis::Vertical, Some(at(0., l))),
                        Hold::FixedLine => {
                            let (line, _) = fixed_line(&mut doc, id, [last[0], last[1] - 20.], [last[0], last[1] + 20.]);
                            (vec![Step::P(s), Step::P(at(30., 0.)), Step::P(at(30., l)), Step::Tied(last, SketchTie::Curve(line))], Axis::Vertical, None)
                        }
                        Hold::FixedPoint => {
                            let (_, point) = fixed_line(&mut doc, id, last, [last[0] - 20., last[1] + 20.]);
                            (vec![Step::P(s), Step::P(at(30., 0.)), Step::P(at(30., l)), Step::Tied(last, SketchTie::Point(point))], Axis::Vertical, None)
                        }
                        Hold::OneArc => (vec![Step::P(s), Step::Arc(last, at(l / 3., l / 2.))], Axis::Vertical, None),
                        Hold::ArcLast => (vec![Step::P(s), Step::P(at(30., 0.)), Step::P(at(30., l)), Step::Arc(last, at(15., l + 8.))], Axis::Vertical, None),
                        Hold::ParallelFree => (vec![Step::P(s), Step::P(at(30., 0.)), Step::Free(at(-h, l / 4.)), Step::Free(last)], Axis::Vertical, None),
                        Hold::OnAxis => (vec![Step::P([10. - l, h]), Step::P([10. - l, 30.]), Step::P([10., 30.]),
                            Step::Tied([10., 0.], SketchTie::Axis(SketchDatum::HorizontalAxis))], Axis::Horizontal, None),
                    };
                    if hold == Hold::ParallelFree {
                        // The closing side would retrace the side before it: the engine takes no
                        // such outline, so the cue promises no close and the click and Return say
                        // why, the chain going on (N-172, 4: one test for the cue and the act).
                        failures.extend(no_close(&mut doc, id, &steps, close).into_iter().map(|f| format!("{cell}: {f}")));
                        continue;
                    }
                    let (receipt, drawn, read) = draw_steps(&mut doc, id, &steps, close);
                    let doc = saved(&doc);
                    failures.extend(close_claims(&doc, id, &drawn, &read, close == Close::Click, &receipt).into_iter().map(|f| format!("{cell}: {f}")));
                    let (first, end) = (drawn[0], *drawn.last().unwrap());
                    let word = if axis == Axis::Vertical { "vertical" } else { "horizontal" };
                    // N-172 (1), by hand: moved alone (b); else square already where the hair
                    // reads 0 mm; else not squared.
                    let state = if squared.is_some() { "moves" } else if n(h) == "0" { "already" } else { "not" };
                    // The saved corners: where drawn, the last where (b) puts it; square already,
                    // within what reads as nothing.
                    let mut want = drawn.clone();
                    if let Some(p) = squared { *want.last_mut().unwrap() = p; }
                    let got = saved_ends(&doc, id, None);
                    let near = |p: P2| got.iter().map(|q| distance(*q, p)).fold(f64::INFINITY, f64::min);
                    let bad = want.iter().find(|&&p| if state == "already" { n(near(p)) != "0" } else { near(p) > 1e-6 });
                    if let Some(p) = bad {
                        failures.push(format!("{cell}: no saved corner at {p:?} ({} mm off); saved {got:?}; {receipt}", near(*p)));
                    }
                    // The closing side's direction: kept, unless the receipt says it is held.
                    let closest = |p: P2| *got.iter().min_by(|a, b| distance(**a, p).total_cmp(&distance(**b, p))).unwrap();
                    let made = direction_on(&doc, id, closest(*want.last().unwrap()), closest(first));
                    // Held already only where a first corner that cannot move meets a last corner
                    // tied off the axis by a hair that reads as nothing.
                    let held = origin && state == "already" && matches!(hold, Hold::FixedLine | Hold::FixedPoint);
                    let want_dir = match state { "not" => None, _ if held => None, _ => Some(axis) };
                    if made != want_dir {
                        failures.push(format!("{cell}: the closing side saved with {made:?}, want {want_dir:?}; {receipt}"));
                    }
                    // The cue word for word, by hand: the side's length, its direction or its
                    // words (N-172, 2), the corners.
                    let from = squared.unwrap_or(end);
                    let length = n(distance(from, first));
                    let tail = match state {
                        "not" => {
                            let degrees = (first[1] - from[1]).atan2(first[0] - from[0]).to_degrees();
                            if ["90", "-90", "180", "-180", "0"].contains(&n(degrees).as_str()) { format!(", {} mm off {word}", n(h)) } else { format!(" at {} degrees", n(degrees)) }
                        }
                        _ => format!(", {word}"),
                    };
                    let cue = format!("Segment {length} mm{tail}, {} corners", drawn.len());
                    if read.2 != cue || read.1 != (state != "not").then_some(axis) || distance(read.0, from) > 1e-9 {
                        failures.push(format!("{cell}: the cue said {:?} along {:?} from {:?}; want {cue:?} from {from:?}", read.2, read.1, read.0));
                    }
                    // The receipt whole, by hand: the relations made (the closing side's
                    // direction where it is kept), then what no cue said: a move that reads as
                    // more than nothing, or a side left unsquared, by Return; that the closing
                    // side is already held, by either.
                    let kept = state != "not" && !held;
                    let (hs, vs, ties) = match hold {
                        Hold::ClickedSquare => (2, 2, 0),
                        Hold::FixedLine | Hold::FixedPoint => (2, 1 + kept as usize, 1),
                        Hold::ArcLast => (1, 1 + kept as usize, 0),
                        Hold::OneArc => (0, kept as usize, 0),
                        Hold::OnAxis => (1 + kept as usize, 2, 1),
                        Hold::ParallelFree => unreachable!(),
                    };
                    let made: Vec<String> = [(hs, "horizontal"), (vs, "vertical"), (ties, "coincident"), (origin as usize, "coincident with the origin")]
                        .into_iter().filter(|(k, _)| *k > 0).map(|(k, name)| format!("{k} {name}")).collect();
                    let made = if made.is_empty() { "Added closed outline".to_owned() } else { format!("Outline added: {}", made.join(", ")) };
                    let sentence = match (close, state) {
                        _ if held && hold == Hold::FixedLine => ". The closing side is already held, its last corner tied to Line 1, and was given no direction".to_owned(),
                        _ if held => ". The closing side is already held, and was given no direction".to_owned(),
                        (Close::Return, "moves") if n(h) != "0" => format!(". The last corner moved {} mm to ({}, {}) so that the closing side is {word}", n(h), n(from[0]), n(from[1])),
                        (Close::Return, "not") => {
                            let off = (h / l).atan().to_degrees();
                            if n(off) == "0" { format!(". The closing side is {} mm off {word} and was not squared", n(h)) } else { format!(". The closing side is {} degrees off {word} and was not squared", n(off)) }
                        }
                        _ => String::new(),
                    };
                    if receipt != format!("{made}{sentence}") {
                        failures.push(format!("{cell}: receipt {receipt:?}, want {:?}", format!("{made}{sentence}")));
                    }
                }
            }
        }
    }
    assert_eq!(cells, 7 * (6 * 2 + 1) * 2);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// Review Z's probe `rz9_rounding_edge`, kept as a test (N-029), against N-172: the band and the
/// words read one rounding. Closes on sides of 57.3, 100 and 1000 mm, in four directions, at
/// angles off the axis on both sides of 0.0005 degrees (where the angle's own words change), and
/// at distances on both sides of 0.0005 mm (where the band's): a close that is not squared is
/// one whose distance reads as more than nothing, and its words (the cue's and the receipt's,
/// from the one function) never read as nothing and never read as the axis; a close square
/// already is one whose distance reads as nothing.
#[test]
fn rz9_rounding_edge() {
    let n = crate::fields::show_number;
    let mut count = 0;
    let mut odd = Vec::new();
    for l in [57.3, 100., 1000.] {
        let hairs = (-2000..=2000).map(|k| l * (0.0005 + k as f64 * 1e-10_f64).to_radians().tan())
            .chain((-2000..=2000).map(|k| 0.0005 + k as f64 * 1e-12));
        for h in hairs {
            for (start, last, axis) in [([0., 0.], [-h, l], Axis::Vertical), ([0., 0.], [h, -l], Axis::Vertical), ([0., 0.], [l, h], Axis::Horizontal), ([0., 0.], [-l, -h], Axis::Horizontal)] {
                count += 1;
                let answer = close_square(start, last, axis, true, None);
                let across = n(h);
                let cue = unsquared_words(start, last, axis, Said::Cue);
                let receipt = unsquared_words(start, last, axis, Said::Receipt);
                let reads_axis = |words: &str| ["at 90 ", "at -90 ", "at 0 ", "at 180 ", "at -180 "].iter().any(|w| words.contains(w));
                let nothing = |words: &str| words.contains(" 0 mm") || words.starts_with("0 ") || words.contains(" 0 degree");
                match answer {
                    CloseSquare::Not if across == "0" || reads_axis(&cue) || nothing(&cue) || nothing(&receipt) =>
                        odd.push(format!("l {l} h {h:e}: Not, the cue {cue:?}, the receipt {receipt:?}")),
                    CloseSquare::Already if across != "0" => odd.push(format!("l {l} h {h:e}: Already at {across} mm")),
                    CloseSquare::Moves(_) => odd.push(format!("l {l} h {h:e}: moved with nothing to move it along")),
                    _ => {}
                }
            }
        }
    }
    assert_eq!(count, 3 * 2 * 4001 * 4);
    assert!(odd.is_empty(), "{} of {count} closes where the band and the words disagree:\n{}", odd.len(), odd.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

/// The limit N-172 (3) accepts, recorded: a last corner tied to a fixed line that slants to the
/// closing axis, the first corner unable to move (on the origin), a hair that reads as nothing
/// (0.0004 mm): the close is square already, the direction is kept, and the corner slides along
/// its line by the hair over the sine of the slant, the corner before it following across: 0.0008
/// mm at 30 degrees (it reads 0.001), 0.0046 mm at 5 degrees (0.005). It stays on its line and
/// the side is square; nothing says the slide. Not repaired; the changelog says it. A change here
/// is a change of what the changelog says.
#[test]
fn the_limit_n172_accepts_a_tied_last_corner_slides_along_a_slanted_fixed_line() {
    let n = crate::fields::show_number;
    let h = 0.0004;
    let mut seen = Vec::new();
    for (slant, slide, before) in [(30., "0.001", "0.001"), (5., "0.005", "0.005")] {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let last = [-h, 40.];
        let u = [f64::sin(f64::to_radians(slant)), f64::cos(f64::to_radians(slant))];
        let (line, _) = fixed_line(&mut doc, id, [last[0] - 20. * u[0], last[1] - 20. * u[1]], [last[0] + 20. * u[0], last[1] + 20. * u[1]]);
        let steps = [Step::P([0., 0.]), Step::P([30., 0.]), Step::P([30., 40.]), Step::Tied(last, SketchTie::Curve(line))];
        let (receipt, _, read) = draw_steps(&mut doc, id, &steps, Close::Return);
        let doc = saved(&doc);
        let got = saved_ends(&doc, id, Some(line));
        let closest = |p: P2| *got.iter().min_by(|a, b| distance(**a, p).total_cmp(&distance(**b, p))).unwrap();
        let (saved_last, saved_before) = (closest(last), closest([30., 40.]));
        let on_line = ((saved_last[0] - last[0]) * u[1] - (saved_last[1] - last[1]) * u[0]).abs();
        seen.push(format!("{slant} degrees: cue {:?}; receipt {receipt:?}; the last corner {} mm to ({:e}, {}), {:e} mm off its line; the corner before {} mm; the closing side {:?}",
            read.2, n(distance(saved_last, last)), saved_last[0], n(saved_last[1]), on_line, n(distance(saved_before, [30., 40.])), direction_on(&doc, id, saved_last, [0., 0.])));
        assert_eq!(read.2, "Segment 40 mm, vertical, 4 corners", "{slant}");
        assert_eq!(receipt, "Outline added: 2 horizontal, 2 vertical, 1 coincident, 1 coincident with the origin", "{slant}");
        assert_eq!(direction_on(&doc, id, saved_last, [0., 0.]), Some(Axis::Vertical), "{slant}");
        assert!(saved_last[0].abs() < 1e-9 && on_line < 1e-9, "{slant}: {saved_last:?}");
        assert_eq!(n(distance(saved_last, last)), slide, "{slant}: the slide, {}", distance(saved_last, last));
        assert!((distance(saved_last, last) - h / slant.to_radians().sin()).abs() < 1e-9, "{slant}: hair over the sine of the slant");
        assert_eq!(n(distance(saved_before, [30., 40.])), before, "{slant}: the corner before follows across");
    }
    println!("{}", seen.join("\n"));
}

/// N-172 (4): the Path's cue promises a close only where its click makes one (N-140, the cue is
/// the act), both asking one test (`closing_click`). Straight, two corners: the cue is word for
/// word as at `3f7afaa3`, the click says the engine's "A path needs at least three different
/// corners" and the path goes on; an arc and two corners: the cue promises, the click closes the
/// D, and its closing side in the band reaches `close_square` as the Line's does (1 mm off over
/// 40: not squared, as drawn); three corners: the cue promises and the click closes. Through the
/// window's own handler, by the saved file.
#[test]
fn the_path_s_cue_promises_a_close_only_where_its_click_makes_one() {
    use super::super::stay_tests::{click, cue, hover, open, press, status};
    use crate::Command;
    use crate::features::SketchCommand;
    let mut failures = Vec::new();
    let save = |cx: &mut makepad_widgets::Cx, app: &mut crate::App, name: &str| {
        let place = crate::tests::temp_place::TempPlace::new(name);
        let path = place.join("path.solid");
        app.s.path = Some(path.clone());
        assert!(app.command(cx, Command::Save));
        crate::tests::wait_for_file(cx, app);
        Document::open(&path).unwrap()
    };
    // Straight, two corners.
    {
        let (mut cx, mut app, id) = open();
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Path))));
        click(&mut cx, &mut app, [-70., -30.]);
        click(&mut cx, &mut app, [-40., -30.]);
        hover(&mut cx, &mut app, [-60., -10.]);
        hover(&mut cx, &mut app, [-70., -30.]);
        let said = cue(&cx, &app).status;
        // As at 3f7afaa3 (`git show 3f7afaa3:app/src/sketch_tools/next.rs`): the segment to the
        // pointer, and no close.
        if said != "Segment 30 mm, horizontal, 2 corners" { failures.push(format!("two corners: the cue said {said:?}")); }
        let answer = press(&mut cx, &mut app, [-70., -30.], false);
        if answer != "A path needs at least three different corners" { failures.push(format!("two corners: the click said {answer:?}")); }
        // The path goes on: the next click makes its third corner, and Escape keeps it.
        click(&mut cx, &mut app, [-40., 10.]);
        if super::super::stay_tests::drawing(&app).corner_count() != 3 { failures.push(format!("two corners: the path did not go on: {}", status(&cx, &app))); }
        if !saved_ends(&app.s.doc, id, None).is_empty() { failures.push("two corners: the refused click added a curve".into()); }
    }
    // An arc and two corners (a D), then three corners.
    for (name, arc) in [("an arc and two corners", true), ("three corners", false)] {
        let (mut cx, mut app, id) = open();
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(SketchTool::Path))));
        click(&mut cx, &mut app, [-70., -30.]);
        let drawn: Vec<P2> = if arc {
            assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Arc)));
            click(&mut cx, &mut app, [-69., 10.]);
            click(&mut cx, &mut app, [-64., -10.]);
            vec![[-70., -30.], [-69., 10.]]
        } else {
            click(&mut cx, &mut app, [-40., -30.]);
            click(&mut cx, &mut app, [-40., 10.]);
            vec![[-70., -30.], [-40., -30.], [-40., 10.]]
        };
        hover(&mut cx, &mut app, [-60., -10.]);
        hover(&mut cx, &mut app, [-70., -30.]);
        let said = cue(&cx, &app).status;
        let want = if arc { "Segment 40.012 mm at -91.432 degrees, 2 corners. A click here closes the path" } else { "Segment 50 mm at -126.87 degrees, 3 corners. A click here closes the path" };
        if said != want { failures.push(format!("{name}: the cue said {said:?}, want {want:?}")); }
        let answer = press(&mut cx, &mut app, [-70., -30.], false);
        if !answer.starts_with("Path added") { failures.push(format!("{name}: the click said {answer:?}")); }
        let doc = save(&mut cx, &mut app, if arc { "path-d" } else { "path-three" });
        let got = saved_ends(&doc, id, None);
        if !same_places(&got, &drawn) || direction_on(&doc, id, *drawn.last().unwrap(), drawn[0]).is_some() {
            failures.push(format!("{name}: saved {got:?}, want {drawn:?}, the closing side with no direction"));
        }
        if crate::features::sketch(&doc, id).unwrap().outline_marks().1.len() != 0 || doc.profile_of(id).map_or(0, |p| p.outlines.len()) != 1 {
            failures.push(format!("{name}: not one closed outline"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// N-172 (2) on the window: review Z's eighth read, F1 and F1b, word for word. A last corner
/// clicked onto a fixed vertical line 0.008 mm off the closing axis over 1000 mm: from a free
/// start, where the first corner was moved 0.008 mm under a cue that said "vertical"; and from
/// the origin, where the cue said "vertical" and the file held none. Now the cue says the
/// distance, a click and Return leave every corner as drawn with no direction, and Return says
/// the distance.
#[test]
fn a_held_last_corner_a_hair_off_on_a_metre_is_said_by_its_distance_on_the_window() {
    use super::super::stay_tests::{click, cue, hover, open, press, status};
    use crate::Command;
    let mut failures = Vec::new();
    for (name, s) in [("F1, free start", [-70., -30.]), ("F1b, from the origin", [0., 0.])] {
        for by_return in [false, true] {
            let cell = format!("{name}, {}", if by_return { "Return" } else { "a click" });
            let (mut cx, mut app, id) = open();
            let last = [s[0] - 0.008, s[1] + 1000.];
            let (line, _) = fixed_line(&mut app.s.doc, id, [last[0], last[1] - 20.], [last[0], last[1] + 20.]);
            let drawn = [s, [s[0] + 30., s[1]], [s[0] + 30., s[1] + 1000.], last];
            for p in drawn { click(&mut cx, &mut app, p); }
            hover(&mut cx, &mut app, [s[0] + 7., s[1] + 9.]);
            hover(&mut cx, &mut app, s);
            let said = cue(&cx, &app).status;
            let want = "Segment 1000 mm, 0.008 mm off vertical, 4 corners. A click here closes the outline";
            if said != want { failures.push(format!("{cell}: the cue said {said:?}, want {want:?}")); }
            let answer = if by_return {
                hover(&mut cx, &mut app, [s[0] + 7., s[1] + 500.]);
                app.sketch_key(&mut cx, makepad_widgets::KeyCode::ReturnKey, false);
                status(&cx, &app)
            } else {
                press(&mut cx, &mut app, s, false)
            };
            let made = if s == [0., 0.] { "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin" } else { "Outline added: 2 horizontal, 1 vertical, 1 coincident" };
            let want = if by_return { format!("{made}. The closing side is 0.008 mm off vertical and was not squared") } else { made.to_owned() };
            if answer != want { failures.push(format!("{cell}: the act said {answer:?}, want {want:?}")); }
            let place = crate::tests::temp_place::TempPlace::new(&format!("held-hair-{}", failures.len()));
            let path = place.join("hair.solid");
            app.s.path = Some(path.clone());
            assert!(app.command(&mut cx, Command::Save));
            crate::tests::wait_for_file(&mut cx, &mut app);
            let doc = Document::open(&path).unwrap();
            let got = saved_ends(&doc, id, Some(line));
            if !same_places(&got, &drawn) || direction_on(&doc, id, last, s).is_some() {
                failures.push(format!("{cell}: saved {got:?} with {:?} on the closing side; want {drawn:?} with none", direction_on(&doc, id, last, s)));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
