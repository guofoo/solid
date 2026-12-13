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

/// N-168, 3 and N-181, 1, by hand: of the segments that run across the closing side by at least
/// as much as they run along it, those that run back (against the first of them), the longest,
/// the later of two equal.
fn traded(segments: &[Typed]) -> usize {
    let across = closing_across(segments);
    let run = |k: usize| unit(segments[k].degrees)[across] * segments[k].length;
    let run_along = |k: usize| unit(segments[k].degrees)[1 - across] * segments[k].length;
    let crossing: Vec<usize> = (0..segments.len()).filter(|&k| run(k).abs() > 1e-9 && run(k).abs() >= run_along(k).abs() * (1. - 1e-9)).collect();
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
/// the words, and the typed lengths before the close.
type CloseCue = (P2, Option<Axis>, String, Vec<(usize, f64)>);

/// Read the sizes from the gesture, before the close can leave one out.
fn typed_lengths(d: &Drawing) -> Vec<(usize, f64)> {
    d.made.iter().filter_map(|(i, line)| Some((*i, crate::fields::without_noise(line.length?)))).collect()
}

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
        (line.from, line.axis, super::super::next::words(&line, d.corners.len()), typed_lengths(&d))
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
    super::PICKS.with(|p| p.borrow_mut().clear());
    d.hover(first);
    assert!(d.blank_click_closes(), "a click on the first corner closes: {}", d.status());
    let Some(super::super::next::Next::Line(line)) = d.next_line("", false) else { panic!("no closing side cued") };
    assert_eq!(line.to, first);
    (line.from, line.axis, d.status(), typed_lengths(d))
}

/// N-172 (3) and (5), N-177, N-181 (3): one check over a close, from its saved document.
/// `drawn`: the corners in the order drawn; `cue`: the cue with the pointer on the first corner
/// (for a close by Return too: a click there would have closed it by the same function);
/// `by_click`: whether that cue was the act's. (i) Every corner is where it was drawn, to what
/// reads as nothing, but the last corner where the act said it moved (the click's cue drew from
/// where it is saved; Return's receipt says the move to the digit); no exception for a corner
/// that follows a length the receipt names (N-181, 3). (ii) The cue and the commit's trade pick
/// one length to give way. (iii) Wherever the cue named an axis, the saved closing side reads on it, and the
/// document holds its direction or the receipt says it is already held. If the solve would
/// move a point, the receipt must instead say the close was not squared and the closing
/// side must have no direction (N-182). The corner check applies in all cases. (iv) No cue and no
/// receipt says a difference that reads as nothing.
fn close_claims(doc: &Document, id: ItemId, drawn: &[P2], cue: &CloseCue, by_click: bool, receipt: &str) -> Vec<String> {
    let n = crate::fields::show_number;
    let mut out = Vec::new();
    out.extend(length_claims(doc, id, drawn.len(), &cue.3));
    // Read the last chain by its own sides. An older endpoint near the drawn
    // corner must not stand in for a corner that moved.
    let sk = crate::features::sketch(doc, id).unwrap();
    let mut sides: Vec<_> = sk.curves.iter().rev().filter(|(k, _)| !sk.is_construction(*k))
        .take(drawn.len()).map(|(_, c)| c.ends().unwrap()).collect();
    assert_eq!(sides.len(), drawn.len());
    sides.reverse();
    let saved: Vec<P2> = sides.iter().enumerate().map(|(i, &(a, b))| {
        let prev = sides[(i + sides.len() - 1) % sides.len()];
        // Both ends are shared in a D. Its first side is the arc as drawn.
        let point = if sides.len() == 2 || prev.0 == a || prev.1 == a { a } else { b };
        sk.points.iter().find(|p| p.0 == point).unwrap().1
    }).collect();
    let last = drawn.len() - 1;
    for (k, (&p, &q)) in drawn.iter().zip(&saved).enumerate() {
        let moved = distance(p, q);
        if reads_as_nothing(moved) { continue; }
        let said = k == last && if by_click { distance(cue.0, q) < 1e-6 } else {
            receipt.contains(&format!("The last corner moved {} mm to ({}, {})", n(moved), n(q[0]), n(q[1])))
        };
        if !said {
            out.push(format!("corner {k} drawn at {p:?} is saved at {q:?}, {} mm away, and nothing says so", n(moved)));
        }
    }
    if let Some(axis) = cue.1 {
        let a = if axis == Axis::Vertical { 0 } else { 1 };
        let (first, end) = (saved[0], saved[last]);
        if !reads_as_nothing((end[a] - first[a]).abs()) {
            out.push(format!("the cue named {axis:?} and the saved closing side is {} mm off it", n((end[a] - first[a]).abs())));
        }
        let direction = direction_on(doc, id, end, first);
        if receipt.ends_with("and was not squared") {
            let off = unsquared_words(drawn[0], drawn[last], axis, Said::Receipt);
            if direction.is_some() || !receipt.ends_with(&format!("The closing side is {off} and was not squared")) {
                out.push(format!("the cue named {axis:?}, the file holds {direction:?}, receipt {receipt:?}"));
            }
        } else if direction != Some(axis) && !receipt.contains("already held") {
            out.push(format!("the cue named {axis:?}; the document holds no direction on the closing side and the receipt does not say it is held"));
        }
    }
    for words in [cue.2.as_str(), receipt] {
        if words.contains(" 0 mm") || words.contains(" 0 degree") {
            out.push(format!("{words:?} says a difference that reads as nothing"));
        }
    }
    // N-181 (2): the cue and the commit's trade ask one function for the length that gives way,
    // and give one answer.
    let picks = super::PICKS.with(|p| std::mem::take(&mut *p.borrow_mut()));
    let cue_picks: Vec<Option<usize>> = picks.iter().filter(|p| p.0 == "cue").map(|p| p.1).collect();
    if let Some(&first) = cue_picks.first() {
        for (by, pick) in &picks {
            if *pick != first { out.push(format!("the {by} picks {pick:?} to give way, the cue {first:?}")); }
        }
    }
    out
}

/// N-191. Inspect the saved pose again with every omitted size constrained.
/// Use the measured length for a dimension implied to within rounding: the
/// question is freedom at this pose, independent of the rounding residual.
/// At tangency a lost length can show up only after the first edit, so inspect
/// that file too and measure its sides directly between their saved endpoints.
fn length_claims(doc: &Document, id: ItemId, count: usize, typed: &[(usize, f64)]) -> Vec<String> {
    let sk = crate::features::sketch(doc, id).unwrap();
    let mut lines: Vec<_> = sk.curves.iter().rev().filter(|(k, _)| !sk.is_construction(*k)).take(count)
        .map(|(k, c)| (*k, c.ends().unwrap())).collect();
    lines.reverse();
    let measured = |doc: &Document, i: usize| {
        let points = &crate::features::sketch(doc, id).unwrap().points;
        let at = |k| points.iter().find(|p| p.0 == k).unwrap().1;
        let (a, b) = lines[i].1;
        distance(at(a), at(b))
    };
    let dimension = |i: usize| sk.constraints.iter().find_map(|&(cid, c)|
        matches!(c, Constraint::Length(k, _) if k == lines[i].0).then_some(cid));
    let mut bad = Vec::new();
    let freedom = |doc: &Document, when: &str, bad: &mut Vec<String>| {
        let got = doc.sketch_state(id).unwrap().freedom;
        let mut all = doc.sketch_geometry(id).unwrap();
        for &(i, _) in typed {
            if dimension(i).is_none() {
                let key = all.constraints.iter().map(|c| c.0).max().unwrap_or(0) + 1;
                all.constraints.push((key, Constraint::Length(lines[i].0, measured(doc, i))));
            }
        }
        let held = all.inspect(None).unwrap().freedom;
        if got != held { bad.push(format!("{when}: freedom {got}, with all lengths {held}")); }
    };
    freedom(doc, "as saved", &mut bad);
    if typed.is_empty() { return bad; }

    // Change the second size by 2, or the first kept size if it gave way. If its neighbour was clicked,
    // dimension that neighbour instead. In particular, widening a 30 mm
    // base beyond its 30.15 mm return would make that close impossible.
    let mut edit = doc.build_snapshot();
    let last = typed.last().unwrap().0;
    let (i, mm, result) = if last > 0 && !typed.iter().any(|&(i, _)| i == last - 1) {
        let i = last - 1;
        let mm = measured(doc, i) + 2.;
        (i, mm, edit.sketch_constrain(id, Constraint::Length(lines[i].0, mm)).map(|_| ()))
    } else {
        let kept = typed.iter().filter_map(|&(i, l)| Some((i, l, dimension(i)?)));
        let Some((i, l, cid)) = kept.min_by_key(|&(i, _, _)| i != 1) else {
            bad.push("no typed length left to edit".into());
            return bad;
        };
        let mm = l + 2.;
        (i, mm, edit.sketch_set_dimension(id, cid, mm).map(|_| ()))
    };
    if let Err(e) = result { bad.push(format!("first edit of side {} to {mm}: {e}", i + 1)); return bad; }
    let edit = saved(&edit);
    freedom(&edit, "first edit", &mut bad);
    for (side, want) in typed.iter().copied().filter(|t| t.0 != i && dimension(t.0).is_some()).chain([(i, mm)]) {
        let got = measured(&edit, side);
        if (got - want).abs() > 1e-6 { bad.push(format!("first edit: side {} saved at {got}, want {want}", side + 1)); }
    }
    bad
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
    let typed = typed_lengths(&d);
    let effect = d.close();
    let receipt = d.commit(&mut doc, id, effect);
    assert_eq!(length_claims(&saved(&doc), id, 4, &typed), Vec::<String>::new());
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
            d.three_point_arc();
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
                        if let Some((from, cued, words, _)) = &cue {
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
            let typed = typed_lengths(drawing(&app));
            let done = press(&mut cx, &mut app, first, false);
            let place = crate::tests::temp_place::TempPlace::new(&format!("close-cue-{cells}"));
            let path = place.join("close.solid");
            app.s.path = Some(path.clone());
            assert!(app.command(&mut cx, Command::Save));
            crate::tests::wait_for_file(&mut cx, &mut app);
            let saved = Document::open(&path).unwrap();
            failures.extend(length_claims(&saved, id, drawn.len(), &typed).into_iter().map(|f| format!("{cell}: {f}")));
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
/// (its end, then a point it passes through), a length typed with the pointer toward a point
/// (`Typed`), the same with Alt held (`TypedFree`: a typed line where the pointer shows), a
/// length and an angle typed together ("30.15 185.7234": `TypedAngle`, its direction held).
#[derive(Clone, Copy, Debug)]
enum Step { P(P2), Tied(P2, SketchTie), Free(P2), Arc(P2, P2), Typed(P2, f64), TypedFree(P2, f64), TypedAngle(f64, f64) }

// Direct document tests have no window to drain. Run expensive commits on
// a worker and return the counters from the thread that did the work.
fn routed(d: &mut Drawing, doc: &mut Document, id: ItemId, effect: Effect, counting: bool) -> (String, usize, usize) {
    let worker = d.needs_worker(crate::features::sketch(doc, id).unwrap(), &effect);
    let run = move |d: &mut Drawing, doc: &mut Document| {
        let prior = COUNTING.replace(counting);
        let probes = PROBES.get();
        let calls = solid_engine::solver_work::calls();
        let receipt = d.commit(doc, id, effect);
        COUNTING.set(prior);
        (receipt, PROBES.get() - probes, solid_engine::solver_work::calls() - calls)
    };
    if !worker { return run(d, doc); }
    let mut draft = std::mem::take(d);
    let mut file = std::mem::replace(doc, Document::new());
    let (send, receive) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        closework::on_worker();
        let answer = run(&mut draft, &mut file);
        send.send((draft, file, answer)).unwrap();
    });
    let (draft, file, answer) = receive.recv_timeout(crate::worker_failures::GATE_WAIT)
        .expect("waiting for the drawing receipt and its saved edit");
    worker.join().unwrap();
    *d = draft;
    *doc = file;
    answer
}

/// Take one step with `d`.
fn step(d: &mut Drawing, step: Step) -> Effect {
    let place = Placement { point: None, free: false };
    match step {
        Step::P(p) => d.place(p, 0.1, place),
        Step::Tied(p, tie) => d.place_tied(p, 0.1, place, vec![tie]),
        Step::Free(p) => d.place(p, 0.1, Placement { point: None, free: true }),
        Step::Arc(end, through) => { d.three_point_arc(); assert_eq!(d.place(end, 0.1, place), Effect::Preview); d.place(through, 0.1, place) }
        Step::Typed(toward, length) => { d.hover(toward); d.typed(&length.to_string()) }
        Step::TypedFree(toward, length) => { d.hover(toward); d.typed_with(&length.to_string(), true) }
        Step::TypedAngle(length, degrees) => d.typed(&format!("{length} {degrees}")),
    }
}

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
    for &s in steps {
        assert_eq!(step(&mut d, s), Effect::Preview, "{s:?}");
    }
    let drawn = d.corners.clone();
    let (first, last) = (drawn[0], *drawn.last().unwrap());
    let read = closing_cue(&mut d, first);
    let effect = match close {
        Close::Click => d.place(first, 0.1, place),
        _ => { d.hover(last); d.close() }
    };
    (routed(&mut d, doc, id, effect, false).0, drawn, read)
}

/// Where the engine takes no closed outline from the chain `steps` draws: the cue with the
/// pointer on the first corner promises no close, the act (a click there, or Return) says the
/// engine's words, nothing is added and the chain goes on.
fn no_close(doc: &mut Document, id: ItemId, steps: &[Step], close: Close) -> Vec<String> {
    let mut out = Vec::new();
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    let place = Placement { point: None, free: false };
    for &s in steps {
        step(&mut d, s);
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
/// Return. By N-177: moved alone where it can be (b); otherwise (none of these chains is typed
/// in full, and a tied last corner never is square by a hair) left as drawn, with no direction,
/// and said in degrees, else by the distance where the angle reads as nothing, else as "less
/// than 0.001 mm" where both do (d). Each cell asserts on the saved document: every corner, the
/// closing side's direction, the cue word for word, the receipt whole; and the one check.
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
                    // N-177, by hand: moved alone (b); else not squared (d), whatever the hair.
                    let state = if squared.is_some() { "moves" } else { "not" };
                    // The saved corners: where drawn, the last where (b) puts it.
                    let mut want = drawn.clone();
                    if let Some(p) = squared { *want.last_mut().unwrap() = p; }
                    let got = saved_ends(&doc, id, None);
                    let near = |p: P2| got.iter().map(|q| distance(*q, p)).fold(f64::INFINITY, f64::min);
                    let bad = want.iter().find(|&&p| near(p) > 1e-6);
                    if let Some(p) = bad {
                        failures.push(format!("{cell}: no saved corner at {p:?} ({} mm off); saved {got:?}; {receipt}", near(*p)));
                    }
                    // The closing side's direction: kept where squared, none where not.
                    let closest = |p: P2| *got.iter().min_by(|a, b| distance(**a, p).total_cmp(&distance(**b, p))).unwrap();
                    let made = direction_on(&doc, id, closest(*want.last().unwrap()), closest(first));
                    let want_dir = (state == "moves").then_some(axis);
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
                            if !["90", "-90", "180", "-180", "0"].contains(&n(degrees).as_str()) { format!(" at {} degrees", n(degrees)) }
                            else if n(h) == "0" { format!(", less than 0.001 mm off {word}") } else { format!(", {} mm off {word}", n(h)) }
                        }
                        _ => format!(", {word}"),
                    };
                    let cue = format!("Segment {length} mm{tail}, {} corners", drawn.len());
                    if read.2 != cue || read.1 != (state != "not").then_some(axis) || distance(read.0, from) > 1e-9 {
                        failures.push(format!("{cell}: the cue said {:?} along {:?} from {:?}; want {cue:?} from {from:?}", read.2, read.1, read.0));
                    }
                    // The receipt whole, by hand: the relations made (the closing side's
                    // direction where it is kept), then what no cue said: a move that reads as
                    // more than nothing, or a side left unsquared, by Return.
                    let kept = state == "moves";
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
                        (Close::Return, "moves") if n(h) != "0" => format!(". The last corner moved {} mm to ({}, {}) so that the closing side is {word}", n(h), n(from[0]), n(from[1])),
                        (Close::Return, "not") => {
                            let off = (h / l).atan().to_degrees();
                            if n(off) != "0" { format!(". The closing side is {} degrees off {word} and was not squared", n(off)) }
                            else if n(h) == "0" { format!(". The closing side is less than 0.001 mm off {word} and was not squared") }
                            else { format!(". The closing side is {} mm off {word} and was not squared", n(h)) }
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

/// Review Z's probe `rz9_rounding_edge`, kept as a test (N-029), against N-177: the band and the
/// words read one rounding. Closes on sides of 57.3, 100 and 1000 mm, in four directions, at
/// angles off the axis on both sides of 0.0005 degrees (where the angle's own words change), and
/// at distances on both sides of 0.0005 mm (where the band's), each asked twice: with the last
/// corner tied (nothing moves it: never square, (d)) and with the chain typed in full and the
/// corner tied to nothing (square already exactly where the distance reads as nothing, (c)). A
/// close not squared has words (the cue's and the receipt's, from the one function) that never
/// read as nothing and never read as the axis, and that say "less than 0.001 mm" exactly where
/// the distance reads as nothing and the angle too.
#[test]
fn rz9_rounding_edge() {
    let n = crate::fields::show_number;
    let mut count = 0;
    let mut less = 0;
    let mut odd = Vec::new();
    for l in [57.3, 100., 1000.] {
        let hairs = (-2000..=2000).map(|k| l * (0.0005 + k as f64 * 1e-10_f64).to_radians().tan())
            .chain((-2000..=2000).map(|k| 0.0005 + k as f64 * 1e-12));
        for h in hairs {
            for (start, last, axis) in [([0., 0.], [-h, l], Axis::Vertical), ([0., 0.], [h, -l], Axis::Vertical), ([0., 0.], [l, h], Axis::Horizontal), ([0., 0.], [-l, -h], Axis::Horizontal)] {
                count += 1;
                let across = n(h);
                let cue = unsquared_words(start, last, axis, Said::Cue);
                let receipt = unsquared_words(start, last, axis, Said::Receipt);
                let reads_axis = |words: &str| ["at 90 ", "at -90 ", "at 0 ", "at 180 ", "at -180 "].iter().any(|w| words.contains(w));
                let nothing = |words: &str| words.contains(" 0 mm") || words.starts_with("0 ") || words.contains(" 0 degree");
                let angle_nothing = n(degrees_off(start, last, axis)) == "0";
                let third = across == "0" && angle_nothing;
                if third { less += 1; }
                let says_less = |words: &str| words.contains("less than 0.001 mm off");
                match close_square(start, last, axis, true, None, None) {
                    CloseSquare::Not if reads_axis(&cue) || nothing(&cue) || nothing(&receipt) =>
                        odd.push(format!("l {l} h {h:e}: Not, the cue {cue:?}, the receipt {receipt:?}")),
                    CloseSquare::Not if says_less(&receipt) != third || (says_less(&cue) && !third) =>
                        odd.push(format!("l {l} h {h:e}: Not, \"less than\" where it is not the third form or none where it is: the cue {cue:?}, the receipt {receipt:?}")),
                    CloseSquare::Not => {}
                    other => odd.push(format!("l {l} h {h:e}: tied, {other:?}")),
                }
                match close_square(start, last, axis, false, None, Some(1.)) {
                    CloseSquare::Already if across != "0" => odd.push(format!("l {l} h {h:e}: Already at {across} mm")),
                    CloseSquare::Not if across == "0" => odd.push(format!("l {l} h {h:e}: typed in full, Not at a distance that reads 0")),
                    CloseSquare::Moves(_) => odd.push(format!("l {l} h {h:e}: moved with nothing to move it along")),
                    _ => {}
                }
            }
        }
    }
    assert_eq!(count, 3 * 2 * 4001 * 4);
    assert!(less > 0, "no close of the third form");
    assert!(odd.is_empty(), "{} of {count} closes where the band and the words disagree:\n{}", odd.len(), odd.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

/// N-177 withdraws N-172 (3)'s accepted limit: a last corner tied to a fixed line that slants to
/// the closing axis, the first corner on the origin, a hair that reads as nothing (0.0004 mm), at
/// 30 and at 5 degrees. Before, the close was square already and the solver slid the corner along
/// its line by the hair over the sine of the slant (0.0008 and 0.0046 mm), unsaid. Now the close
/// is left unsquared and said, and no corner moves: every corner is saved where it was drawn, the
/// closing side holds no direction, by a click and by Return.
#[test]
fn the_limit_n172_accepted_is_withdrawn_a_tied_last_corner_on_a_slanted_line_moves_not() {
    let n = crate::fields::show_number;
    let h = 0.0004;
    let mut failures = Vec::new();
    for slant in [30., 5.] {
        for close in [Close::Click, Close::Return] {
            let cell = format!("{slant} degrees, {close:?}");
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let last = [-h, 40.];
            let u = [f64::sin(f64::to_radians(slant)), f64::cos(f64::to_radians(slant))];
            let (line, _) = fixed_line(&mut doc, id, [last[0] - 20. * u[0], last[1] - 20. * u[1]], [last[0] + 20. * u[0], last[1] + 20. * u[1]]);
            let steps = [Step::P([0., 0.]), Step::P([30., 0.]), Step::P([30., 40.]), Step::Tied(last, SketchTie::Curve(line))];
            let (receipt, drawn, read) = draw_steps(&mut doc, id, &steps, close);
            let doc = saved(&doc);
            failures.extend(close_claims(&doc, id, &drawn, &read, close == Close::Click, &receipt).into_iter().map(|f| format!("{cell}: {f}")));
            let got = saved_ends(&doc, id, Some(line));
            for p in &drawn {
                let near = got.iter().map(|q| distance(*q, *p)).fold(f64::INFINITY, f64::min);
                if near > 1e-9 { failures.push(format!("{cell}: the corner drawn at {p:?} moved {} mm", n(near))); }
            }
            if direction_on(&doc, id, last, [0., 0.]).is_some() { failures.push(format!("{cell}: the closing side holds a direction")); }
            // 0.0004 over 40 is 0.00057 degrees: it reads 0.001.
            if read.2 != "Segment 40 mm at -89.999 degrees, 4 corners" || read.1.is_some() {
                failures.push(format!("{cell}: the cue {:?} along {:?}", read.2, read.1));
            }
            let want = match close {
                Close::Return => "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin. The closing side is 0.001 degrees off vertical and was not squared",
                _ => "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin",
            };
            if receipt != want { failures.push(format!("{cell}: receipt {receipt:?}, want {want:?}")); }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What N-177 holds a close to, a cell for each: (b)'s new arm, the last corner swung about the
/// corner before onto the axis where the side before has a typed length and no held direction
/// and the hair reads as nothing (review AK's AK-1: 30, 40 typed, 30.15 typed toward (0, 37);
/// sides typed at 2.5, 3, 30 and 45 degrees, a hair on either side of the axis; toward (0, 30);
/// typed with Alt at 0.5 and 0.05 degrees; the 40 clicked; both clicked), and where it does not
/// (the circle short of the axis, 29.9996 with Alt; a swing beyond N-168's bound on a closing side
/// of 2 mm); a side before typed with its angle (held: no swing; typed in full: (c)); (c), a chain
/// typed in full beside the same chain with one side clicked; ties a hair
/// off (a fixed point, a fixed circle crossing at 30 degrees, a closing side of 0.5 mm held 0.0004
/// off); (a) alone, a tied last corner exactly on the axis. Each by a click on the first corner
/// and by Return, on the saved document: every corner (the last where the swing puts it, by
/// hand), the closing side's direction, the cue and the receipt word for word, and the one check.
#[test]
fn n177_a_close_hands_the_solver_nothing_it_has_not_been_told_the_size_of() {
    let n = crate::fields::show_number;
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Want { Moves, Already, Not }
    type Setup = Box<dyn Fn(&mut Document, ItemId) -> Vec<Step>>;
    struct Row { name: String, setup: Setup, want: Want, made: String, cue: Option<&'static str>, ret: Option<&'static str> }
    let o = [0., 0.];
    let four = |x: f64| (x * 1e4).round() / 1e4;
    let typed_30_40 = || vec![Step::P([0., 0.]), Step::Typed([6., 0.], 30.), Step::Typed([30., 6.], 40.)];
    let row = |name: String, setup: Setup, want: Want, made: &str| Row { name, setup, want, made: made.to_owned(), cue: None, ret: None };
    let squared = "Outline added: 1 horizontal, 2 vertical, 3 length dimension, 1 coincident with the origin";
    let unsquared = "Outline added: 1 horizontal, 1 vertical, 3 length dimension, 1 coincident with the origin";
    let mut rows = vec![Row {
        cue: Some("Segment 36.996 mm, vertical, 4 corners"),
        ret: Some("Outline added: 1 horizontal, 2 vertical, 3 length dimension, 1 coincident with the origin. The last corner moved 0.004 mm to (0, 36.996) so that the closing side is vertical"),
        ..row("AK-1: 30, 40, then 30.15 toward (0, 37)".into(), Box::new(move |_, _| { let mut s = typed_30_40(); s.push(Step::Typed([0., 37.], 30.15)); s }), Want::Moves, squared)
    }];
    for slant in [2.5f64, 3., 30., 45.] {
        for hair in [0.0004f64, -0.0004] {
            let (s, c) = slant.to_radians().sin_cos();
            let length = four((30. - hair) / c);
            rows.push(row(format!("30, 40, then {length} at {slant} degrees (hair {hair})"),
                Box::new(move |_, _| { let mut steps = typed_30_40(); steps.push(Step::Typed([30. - 120. * c, 40. - 120. * s], length)); steps }), Want::Moves, squared));
        }
    }
    rows.push(row("30, 40, then 31.623 toward (0, 30)".into(), Box::new(move |_, _| { let mut s = typed_30_40(); s.push(Step::Typed([0., 30.], 31.623)); s }), Want::Moves, squared));
    // Alt: a typed line where the pointer shows, with no direction, at any slant.
    for (slant, hair, want) in [(0.5f64, -0.0004f64, Want::Moves), (0.05, -0.0004, Want::Moves), (0.05, 0.0004, Want::Not)] {
        let (s, c) = slant.to_radians().sin_cos();
        let length = four((30. - hair) / c);
        let made = if want == Want::Moves { squared } else { unsquared };
        rows.push(row(format!("30, 40, then {length} with Alt at {slant} degrees (hair {hair}{})", if want == Want::Not { ": the circle does not reach the axis" } else { "" }),
            Box::new(move |_, _| { let mut steps = typed_30_40(); steps.push(Step::TypedFree([30. - 120. * c, 40. - 120. * s], length)); steps }), want, made));
    }
    // The swing beyond the bound: a closing side of 2 mm (bound 0.07 mm), a swing of 0.15 mm.
    {
        let (s, c) = 0.005f64.to_radians().sin_cos();
        let length = four(30.0004 / c);
        rows.push(row(format!("30, 2, then {length} with Alt at 0.005 degrees: the swing beyond the bound"),
            Box::new(move |_, _| vec![Step::P(o), Step::Typed([6., 0.], 30.), Step::Typed([30., 6.], 2.), Step::TypedFree([30. - 120. * c, 2. - 120. * s], length)]), Want::Not, unsquared));
    }
    rows.push(Row {
        cue: Some("Segment 36.996 mm, vertical, 4 corners"),
        ..row("30 typed, the 40 clicked, then 30.15 toward (0, 37)".into(), Box::new(move |_, _| vec![Step::P(o), Step::Typed([6., 0.], 30.), Step::P([30., 40.]), Step::Typed([0., 37.], 30.15)]), Want::Moves,
            "Outline added: 1 horizontal, 2 vertical, 2 length dimension, 1 coincident with the origin")
    });
    rows.push(row("both clicked, then 30.15 toward (0, 37)".into(), Box::new(move |_, _| vec![Step::P(o), Step::P([30., 0.]), Step::P([30., 40.]), Step::Typed([0., 37.], 30.15)]), Want::Moves,
        "Outline added: 1 horizontal, 2 vertical, 1 length dimension, 1 coincident with the origin"));
    // A typed angle holds the side's direction: no swing; the chain is typed in full, so (c),
    // and the long side running back gives way (ruling 1).
    for (degrees, hair) in [(185.7234, 0.0003), (185.712, -0.0003)] {
        rows.push(row(format!("30, 40, then \"30.15 {degrees}\": a typed angle (hair {hair})"), Box::new(move |_, _| { let mut s = typed_30_40(); s.push(Step::TypedAngle(30.15, degrees)); s }), Want::Already,
            "Outline added: 1 horizontal, 2 vertical, 2 length dimension, 1 angle dimension, 1 coincident with the origin. The length of Line 3, 30.15 mm, follows from the close and was not added"));
    }
    // (c): typed in full, beside one side clicked.
    rows.push(row("20, 10, 20.0001, typed in full".into(), Box::new(move |_, _| vec![Step::P(o), Step::Typed([6., 0.], 20.), Step::Typed([20., 6.], 10.), Step::Typed([14., 10.], 20.0001)]), Want::Already,
        "Outline added: 2 horizontal, 2 vertical, 2 length dimension, 1 coincident with the origin. The length of Line 3, 20.0001 mm, follows from the close and was not added"));
    rows.push(Row {
        cue: Some("Segment 10 mm at -89.999 degrees, 4 corners"),
        ret: Some("Outline added: 2 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin. The closing side is 0.001 degrees off vertical and was not squared"),
        ..row("20 typed, the 10 clicked, 20.0001 typed".into(), Box::new(move |_, _| vec![Step::P(o), Step::Typed([6., 0.], 20.), Step::P([20., 10.]), Step::Typed([14., 10.], 20.0001)]), Want::Not,
            "Outline added: 2 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin")
    });
    // Ties a hair off: no corner moves, the close is not squared.
    rows.push(row("tied to a fixed point 0.0004 off over 40".into(), Box::new(move |doc, id| {
        let (_, point) = fixed_line(doc, id, [-0.0004, 40.], [-20.0004, 60.]);
        vec![Step::P(o), Step::P([30., 0.]), Step::P([30., 40.]), Step::Tied([-0.0004, 40.], SketchTie::Point(point))]
    }), Want::Not, "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin"));
    rows.push(row("tied to a fixed circle crossing the axis at 30 degrees, 0.0004 off over 40".into(), Box::new(move |doc, id| {
        // The circle's tangent at the last corner is 30 degrees off the vertical.
        let last = [-0.0004, 40.];
        let r = 20.;
        let centre = [last[0] + r * 30f64.to_radians().cos(), last[1] - r * 30f64.to_radians().sin()];
        let circle = doc.sketch_add_curve(id, LooseCurve::Circle { center: SketchPoint::At(centre), radius: r }).unwrap();
        let g = doc.sketch_geometry(id).unwrap();
        let c = g.points.iter().find(|p| distance(p.1, centre) < 1e-12).unwrap().0;
        doc.sketch_constrain(id, Constraint::Fix(c)).unwrap();
        doc.sketch_constrain(id, Constraint::Radius(circle, r)).unwrap();
        vec![Step::P(o), Step::P([30., 0.]), Step::P([30., 40.]), Step::Tied(last, SketchTie::Curve(circle))]
    }), Want::Not, "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin"));
    rows.push(Row {
        cue: Some("Segment 0.5 mm at -89.954 degrees, 4 corners"),
        ret: Some("Outline added: 1 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin. The closing side is 0.046 degrees off vertical and was not squared"),
        ..row("a closing side of 0.5 mm, tied to a fixed point 0.0004 off".into(), Box::new(move |doc, id| {
            let (_, point) = fixed_line(doc, id, [-0.0004, 0.5], [-20.0004, 20.5]);
            vec![Step::P(o), Step::P([30., 0.]), Step::P([30., 20.]), Step::Tied([-0.0004, 0.5], SketchTie::Point(point))]
        }), Want::Not, "Outline added: 1 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin")
    });
    // (a) alone: tied, exactly on the axis.
    rows.push(row("(a): tied to a fixed line exactly on the axis, free start".into(), Box::new(move |doc, id| {
        let (line, _) = fixed_line(doc, id, [-70., 0.], [-70., 20.]);
        vec![Step::P([-70., -30.]), Step::P([-40., -30.]), Step::P([-40., 10.]), Step::Tied([-70., 10.], SketchTie::Curve(line))]
    }), Want::Already, "Outline added: 2 horizontal, 2 vertical, 1 coincident"));
    rows.push(row("(a): tied to a fixed line exactly on the axis, from the origin".into(), Box::new(move |doc, id| {
        let (line, _) = fixed_line(doc, id, [0., 30.], [0., 50.]);
        vec![Step::P(o), Step::P([30., 0.]), Step::P([30., 40.]), Step::Tied([0., 40.], SketchTie::Curve(line))]
    }), Want::Already, "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin. The closing side is already held, its last corner tied to Line 1, and was given no direction"));

    let mut failures = Vec::new();
    let mut cells = 0;
    let mut seen = Vec::new();
    for r in &rows {
        for close in [Close::Click, Close::Return] {
            cells += 1;
            let cell = format!("{}, {close:?}", r.name);
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let steps = (r.setup)(&mut doc, id);
            let (receipt, drawn, read) = draw_steps(&mut doc, id, &steps, close);
            let doc = saved(&doc);
            failures.extend(close_claims(&doc, id, &drawn, &read, close == Close::Click, &receipt).into_iter().map(|f| format!("{cell}: {f}")));
            let (first, last) = (drawn[0], *drawn.last().unwrap());
            let before = drawn[drawn.len() - 2];
            // By hand: the closing axis is the vertical through the first corner; the swing keeps
            // the typed length from the corner before, the nearer meeting.
            let typed = match steps.last() { Some(Step::Typed(_, l) | Step::TypedFree(_, l) | Step::TypedAngle(l, _)) => Some(*l), _ => None };
            let moved = typed.map(|l| [first[0], before[1] - (l * l - (first[0] - before[0]).powi(2)).sqrt()]);
            let mut want = drawn.clone();
            if r.want == Want::Moves { *want.last_mut().unwrap() = moved.expect("a typed side before"); }
            let got = saved_ends(&doc, id, None);
            let near = |p: P2| got.iter().map(|q| distance(*q, p)).fold(f64::INFINITY, f64::min);
            for p in &want {
                // Square already by a hair: the length named gives way, by what reads as nothing.
                let off = near(*p);
                if if r.want == Want::Already { n(off) != "0" } else { off > 1e-6 } {
                    failures.push(format!("{cell}: no saved corner at {p:?} ({} mm off); saved {got:?}", n(off)));
                }
            }
            let end = *want.last().unwrap();
            let closest = |p: P2| *got.iter().min_by(|a, b| distance(**a, p).total_cmp(&distance(**b, p))).unwrap();
            let held = receipt.contains("already held");
            let direction = direction_on(&doc, id, closest(end), closest(first));
            let want_dir = (r.want != Want::Not && !held).then_some(Axis::Vertical);
            if direction != want_dir {
                failures.push(format!("{cell}: the closing side holds {direction:?}, want {want_dir:?}"));
            }
            // The cue, by hand.
            let (dx, dy) = (first[0] - end[0], first[1] - end[1]);
            let tail = if r.want != Want::Not { ", vertical".to_owned() } else {
                let degrees = dy.atan2(dx).to_degrees();
                if !["90", "-90"].contains(&n(degrees).as_str()) { format!(" at {} degrees", n(degrees)) }
                else if n(dx.abs()) == "0" { ", less than 0.001 mm off vertical".to_owned() } else { format!(", {} mm off vertical", n(dx.abs())) }
            };
            let cue = format!("Segment {} mm{tail}, {} corners", n(dx.hypot(dy)), drawn.len());
            if read.2 != cue || r.cue.is_some_and(|c| c != read.2) || read.1 != (r.want != Want::Not).then_some(Axis::Vertical) || distance(read.0, end) > 1e-9 {
                failures.push(format!("{cell}: the cue {:?} along {:?} from {:?}; want {cue:?} ({:?}) from {end:?}", read.2, read.1, read.0, r.cue));
            }
            // The receipt, by hand.
            let sentence = match (close, r.want) {
                (Close::Return, Want::Moves) if n(distance(last, end)) != "0" =>
                    format!(". The last corner moved {} mm to ({}, {}) so that the closing side is vertical", n(distance(last, end)), n(end[0]), n(end[1])),
                (Close::Return, Want::Not) => {
                    let off = (dx.abs() / dy.abs()).atan().to_degrees();
                    format!(". The closing side is {} and was not squared",
                        if n(off) != "0" { format!("{} degrees off vertical", n(off)) } else if n(dx.abs()) != "0" { format!("{} mm off vertical", n(dx.abs())) } else { "less than 0.001 mm off vertical".to_owned() })
                }
                _ => String::new(),
            };
            let want_receipt = format!("{}{sentence}", r.made);
            if receipt != want_receipt || (close == Close::Return && r.ret.is_some_and(|w| w != receipt)) {
                failures.push(format!("{cell}: receipt {receipt:?}, want {want_receipt:?} ({:?})", r.ret));
            }
            seen.push(format!("{cell}: cue {:?}; receipt {receipt:?}; the last corner {} mm", read.2, n(near(last).min(distance(last, end)))));
        }
    }
    println!("{}", seen.join("\n"));
    assert_eq!(cells, 2 * (1 + 8 + 1 + 3 + 1 + 2 + 2 + 2 + 3 + 2));
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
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
        failures.extend(length_claims(&doc, id, drawn.len(), &[]));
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
            failures.extend(length_claims(&doc, id, drawn.len(), &[]));
            let got = saved_ends(&doc, id, Some(line));
            if !same_places(&got, &drawn) || direction_on(&doc, id, last, s).is_some() {
                failures.push(format!("{cell}: saved {got:?} with {:?} on the closing side; want {drawn:?} with none", direction_on(&doc, id, last, s)));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Review AK's S2: the Path's click on its first corner asks the engine's test before the add
/// (N-173), so each refusal is said in the engine's words, without the document's "Outline 1: ",
/// as the Line's click always said it; the chain goes on and nothing is added. Two corners (the
/// Path; the Line's cue refuses its own way), three corners in a line, a bow tie, a close that
/// retraces a side; for the Path and the Line.
#[test]
fn the_path_s_refusals_on_its_first_corner_are_said_as_the_line_s() {
    let cases: [(&str, &[P2], &str); 4] = [
        ("two corners", &[[-70., -30.], [-40., -30.]], "A path needs at least three different corners"),
        ("three in a line", &[[0., 0.], [30., 0.], [60., 0.]], "The outline encloses no usable area"),
        ("a bow tie", &[[0., 0.], [30., 0.], [0., 30.], [30., 30.]], "The outline crosses itself"),
        ("a retrace", &[[-70., -30.], [-40., -30.], [-40., 10.], [-70., 10.], [-70., -50.]], "Two sides of the outline overlap."),
    ];
    let mut failures = Vec::new();
    for tool in [SketchTool::Path, SketchTool::Line] {
        for (name, corners, words) in cases {
            if tool == SketchTool::Line && corners.len() < 3 { continue; }
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let mut d = Drawing::default();
            d.choose(tool);
            d.set_reach(8. / 3.29, false);
            let place = Placement { point: None, free: false };
            for &p in corners { assert_eq!(d.place(p, 0.1, place), Effect::Preview, "{tool:?} {name}"); }
            let effect = d.place(corners[0], 0.1, place);
            let said = format!("{effect:?}");
            let refused = effect == Effect::Say(words.into());
            if !refused { d.commit(&mut doc, id, effect); }
            if !refused || !d.in_progress() || d.corners.len() != corners.len()
                || !crate::features::sketch(&doc, id).unwrap().outlines.is_empty() {
                failures.push(format!("{tool:?}, {name}: {said}, in progress {}, {} corners; want {words:?}", d.in_progress(), d.corners.len()));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// N-181: ruling 1's pick takes a typed length only on a side that runs back across the closing
/// axis by at least as much as it runs along it, and (c) calls a hair square only where the
/// length so picked takes it up by a move that reads as nothing (the hair times its side's
/// length over its run across). Review AK's second read, every row of its table, typed in full
/// with `<length> <angle>`: the wall leaning in 3 degrees (AK-2) with 27.907, 27.9066 and 27.91
/// back; at 10 degrees; at 91 and 87 degrees; the wide one; two triangles (nothing can give way);
/// the rectangle with 20.0004; a side at 45 degrees to the closing axis (kept, the measure
/// decides) and one at 44.999 (left out); a side at 50 degrees with a hair the measure refuses
/// and one it takes. From the origin and from a free start, by a click and by Return, on the
/// saved document: every corner where it was drawn, to what reads as nothing; the closing
/// side's direction; the cue and the receipt word for word; the one check; and the edit after
/// (Length 1 two longer): every corner by hand from the lengths the file holds.
#[test]
fn n181_a_length_gives_way_only_on_a_side_that_runs_back_and_a_hair_only_where_it_takes_it_up() {
    let n = crate::fields::show_number;
    let c50 = |hair: f64| format!("{:.4} 140", (30. - hair) / 40f64.to_radians().cos());
    // (the chain, the line that gives way: none where the close is not squared)
    let rows: Vec<(Vec<String>, Option<usize>)> = [
        (&["30 0", "40 93", "27.907 180"][..], Some(3)),
        (&["30 0", "40 93", "27.9066 180"], Some(3)),
        (&["30 0", "40 93", "27.91 180"], None),
        (&["30 0", "40 100", "23.054 180"], Some(3)),
        (&["30 0", "40 91", "29.302 180"], Some(3)),
        (&["60 0", "20 93", "58.953 180"], Some(3)),
        (&["30 0", "40 87", "32.093 180"], Some(3)),
        (&["30 0", "573.2273 93"], None),
        (&["30 0", "172.7654 100"], None),
        (&["20 0", "10 90", "20.0004 180"], Some(3)),
        (&["30 0", "42.4264 135"], Some(2)),
        (&["30 0", "42.4271 134.999"], None),
    ].into_iter().map(|(t, g)| (t.iter().map(|s| s.to_string()).collect(), g))
        // At 50 degrees to the axis: a hair of 0.0004 the measure refuses (0.0004 / sin 50 reads
        // 0.001), and 0.0003 it takes.
        .chain([(vec!["30 0".to_owned(), c50(0.0004)], None), (vec!["30 0".to_owned(), c50(0.0003)], Some(2))])
        .collect();
    let unit = |h: f64| { let (s, c) = h.to_radians().sin_cos(); let clean = |v: f64| if v.abs() < 1e-12 { 0. } else { v }; [clean(c), clean(s)] };
    let parse = |t: &str| { let mut it = t.split(' ').map(|v| v.parse::<f64>().unwrap()); (it.next().unwrap(), it.next().unwrap()) };
    let mut failures = Vec::new();
    let mut cells = 0;
    let mut seen = Vec::new();
    for (texts, gives) in &rows {
        let sides: Vec<(f64, f64)> = texts.iter().map(|t| parse(t)).collect();
        for s in [[0., 0.], [-70., -30.]] {
            for close in [Close::Click, Close::Return] {
                cells += 1;
                let origin = s == [0., 0.];
                let cell = format!("{}, {}, {close:?}", texts.join(", "), if origin { "from the origin" } else { "free start" });
                let mut doc = Document::new();
                let id = doc.add_sketch(Plane::Xy);
                let mut steps = vec![Step::P(s)];
                steps.extend(sides.iter().map(|&(l, h)| Step::TypedAngle(l, h)));
                let (receipt, drawn, read) = draw_steps(&mut doc, id, &steps, close);
                let doc = saved(&doc);
                failures.extend(close_claims(&doc, id, &drawn, &read, close == Close::Click, &receipt).into_iter().map(|f| format!("{cell}: {f}")));
                let (first, last) = (drawn[0], *drawn.last().unwrap());
                // Every corner where it was drawn, to what reads as nothing.
                let got = saved_ends(&doc, id, None);
                let closest = |p: P2| *got.iter().min_by(|a, b| distance(**a, p).total_cmp(&distance(**b, p))).unwrap();
                for p in &drawn {
                    if n(distance(closest(*p), *p)) != "0" { failures.push(format!("{cell}: the corner drawn at {p:?} is saved at {:?}", closest(*p))); }
                }
                let squared = gives.is_some();
                let direction = direction_on(&doc, id, closest(last), closest(first));
                if direction != squared.then_some(Axis::Vertical) { failures.push(format!("{cell}: the closing side holds {direction:?}")); }
                // The cue, by hand.
                let (dx, dy) = (first[0] - last[0], first[1] - last[1]);
                let tail = if squared { ", vertical".to_owned() } else {
                    let degrees = dy.atan2(dx).to_degrees();
                    if !["90", "-90"].contains(&n(degrees).as_str()) { format!(" at {} degrees", n(degrees)) }
                    else if n(dx.abs()) == "0" { ", less than 0.001 mm off vertical".to_owned() } else { format!(", {} mm off vertical", n(dx.abs())) }
                };
                let cue = format!("Segment {} mm{tail}, {} corners", n(dx.hypot(dy)), drawn.len());
                if read.2 != cue || read.1 != squared.then_some(Axis::Vertical) { failures.push(format!("{cell}: the cue {:?} along {:?}; want {cue:?}", read.2, read.1)); }
                // The receipt, by hand: the sides' directions and sizes, the closing side's, then
                // the length that gives way, or the close left unsquared (by Return).
                let along = |h: f64, a: f64| (h - a).rem_euclid(180.) == 0.;
                let horizontal = sides.iter().filter(|s| along(s.1, 0.)).count();
                let vertical = sides.iter().filter(|s| along(s.1, 90.)).count() + squared as usize;
                let angles = sides.iter().filter(|s| !along(s.1, 0.) && !along(s.1, 90.)).count();
                let lengths = sides.len() - squared as usize;
                let made: Vec<String> = [(horizontal, "horizontal"), (vertical, "vertical"), (lengths, "length dimension"), (angles, "angle dimension"), (origin as usize, "coincident with the origin")]
                    .into_iter().filter(|(k, _)| *k > 0).map(|(k, name)| format!("{k} {name}")).collect();
                let sentence = match (gives, close) {
                    (Some(j), _) => format!(". The length of Line {j}, {} mm, follows from the close and was not added", crate::fields::full_number(sides[j - 1].0)),
                    (None, Close::Return) => {
                        let off = (dx.abs() / dy.abs()).atan().to_degrees();
                        format!(". The closing side is {} and was not squared", if n(off) != "0" { format!("{} degrees off vertical", n(off)) }
                            else if n(dx.abs()) != "0" { format!("{} mm off vertical", n(dx.abs())) } else { "less than 0.001 mm off vertical".to_owned() })
                    }
                    _ => String::new(),
                };
                let want = format!("Outline added: {}{sentence}", made.join(", "));
                if receipt != want { failures.push(format!("{cell}: receipt {receipt:?}, want {want:?}")); }
                // The edit after: Length 1 two longer. By hand from the saved first corner: the
                // typed lengths walked, the one that gave way solved so that the last corner is
                // on the vertical through the first; unsquared, every length as typed.
                let mut doc = doc;
                let Some((cid, v)) = length_on(&doc, id, closest(first), closest(drawn[1])) else { failures.push(format!("{cell}: no Length 1")); continue };
                let result = doc.sketch_set_dimension(id, cid, v + 2.);
                let doc = saved(&doc);
                let ends = saved_ends(&doc, id, None);
                let start = *ends.iter().min_by(|a, b| distance(**a, first).total_cmp(&distance(**b, first))).unwrap();
                let mut lengths: Vec<f64> = sides.iter().map(|s| s.0).collect();
                lengths[0] += 2.;
                if let Some(j) = gives {
                    let sum: f64 = (0..sides.len()).filter(|&i| i != j - 1).map(|i| lengths[i] * unit(sides[i].1)[0]).sum();
                    lengths[j - 1] = -sum / unit(sides[j - 1].1)[0];
                }
                let mut want = vec![start];
                for (i, &(_, h)) in sides.iter().enumerate() {
                    let p = *want.last().unwrap();
                    want.push([p[0] + lengths[i] * unit(h)[0], p[1] + lengths[i] * unit(h)[1]]);
                }
                let bad: Vec<String> = want.iter().filter(|p| ends.iter().all(|q| distance(*q, **p) > 1e-6)).map(|p| format!("{p:?}")).collect();
                if result.is_err() || !bad.is_empty() {
                    failures.push(format!("{cell}: Length 1 at {}: {result:?}; no saved corner at {}; saved {ends:?}", v + 2., bad.join(" ")));
                }
                seen.push(format!("{cell}: cue {:?}; receipt {receipt:?}; then Length 1 at {}: {}", read.2, v + 2., ends.iter().map(|p| format!("({}, {})", n(p[0]), n(p[1]))).collect::<Vec<_>>().join(" ")));
            }
        }
    }
    println!("{}", seen.join("\n"));
    assert_eq!(cells, 14 * 4);
    assert!(failures.is_empty(), "{} lines of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// N-181 (1), the pick alone: each side its typed length (none for a click) and its run; the
/// closing axis vertical. A side at 45 degrees is kept whatever its last bit; one at 44.999 (heading 134.999) is
/// left out; a side along the axis never gives way; the first that remains says forward.
#[test]
fn n181_the_pick() {
    let at = |l: f64, h: f64| { let (s, c) = h.to_radians().sin_cos(); (Some(l), [l * c, l * s]) };
    let click = |run: P2| (None, run);
    let cases: Vec<(&str, Vec<(Option<f64>, P2)>, Option<usize>)> = vec![
        ("the leaning wall: the top", vec![at(30., 0.), at(40., 93.), at(27.907, 180.)], Some(2)),
        ("a triangle: none", vec![at(30., 0.), at(573.2273, 93.)], None),
        ("45 degrees: kept", vec![at(30., 0.), at(42.4264, 135.)], Some(1)),
        ("45 degrees the other way: kept", vec![at(30., 0.), at(42.4264, 225.)], Some(1)),
        ("44.999 degrees: left out", vec![at(30., 0.), at(42.4271, 134.999)], None),
        ("the longest of two running back", vec![at(30., 0.), at(10., 90.), at(10., 180.), at(5., 90.), at(20., 180.)], Some(4)),
        ("the later of two equal", vec![at(30., 0.), at(15., 180.), at(5., 90.), at(15., 180.)], Some(3)),
        ("a clicked side gives nothing way", vec![at(30., 0.), at(40., 90.), click([-30., 0.])], None),
        ("the first remaining says forward", vec![at(40., 93.), at(30., 180.), at(40., 90.), at(30., 0.)], Some(3)),
    ];
    for (name, sides, want) in cases {
        assert_eq!(gives_way(&sides, Axis::Vertical), want, "{name}");
        let turned: Vec<(Option<f64>, P2)> = sides.iter().map(|&(l, r)| (l, [-r[1], r[0]])).collect();
        assert_eq!(gives_way(&turned, Axis::Horizontal), want, "{name}, turned");
    }
}

/// AK-3, including the old cue to exercise the trial independently, and the same
/// nearly horizontal Alt side one step earlier, followed by a held horizontal.
#[test]
fn n182_the_cue_moves_only_the_last_corner_and_the_trial_refuses_a_silent_move() {
    #[derive(Clone, Copy, Debug)]
    enum Case { Swing, OldCue, Earlier, Tied(f64) }
    use Case::*;
    let n = crate::fields::show_number;
    let mut failures = Vec::new();
    let mut cells = 0;
    let (_, mut app, _) = super::super::stay_tests::open();
    let alt = [(30f64, 0.007f64), (30., 0.004), (30.0000005, 0.003)];
    let rows = [Swing, OldCue].into_iter().flat_map(|case| alt.map(|(l, h)| (case, l, h)));
    for (case, length, rise) in rows.chain([
        (Earlier, 30., 0.007), (Earlier, 30., 0.004),
        (Tied(0.01), 0., 0.), (Tied(0.05), 0., 0.),
    ]) {
        for start in [[0., 0.], [-70., -30.]] {
            let origin = start == [0., 0.];
            let at = |x: f64, y: f64| [start[0] + x, start[1] + y];
            for close in [Close::Click, Close::Return] {
                cells += 1;
                let cell = format!("{case:?} {length} +{rise} from {start:?} {close:?}");
                let mut doc = Document::new();
                let id = doc.add_sketch(Plane::Xy);
                let mut steps = vec![Step::P(start)];
                let (made, refused) = match case {
                    Tied(angle) => {
                        let last = at(-9e-7, 40.);
                        let (x, y) = angle.to_radians().sin_cos();
                        let (line, _) = fixed_line(&mut doc, id, at(-9e-7 - 20. * x, 40. - 20. * y), at(-9e-7 + 20. * x, 40. + 20. * y));
                        steps.extend([Step::P(at(30., 0.)), Step::P(at(30., 40.)), Step::Tied(last, SketchTie::Curve(line))]);
                        // With a free start the first corner can take up the hair.
                        (if origin { "2 horizontal, 1 vertical, 1 coincident" } else { "2 horizontal, 2 vertical, 1 coincident" }, origin)
                    }
                    _ => {
                        let earlier = matches!(case, Earlier);
                        let width = if earlier { 35. } else { 30. };
                        let toward = at(width - (length * length - rise * rise).sqrt(), 40. + rise);
                        steps.extend([Step::Typed(at(6., 0.), width), Step::Typed(at(width, 6.), 40.), Step::TypedFree(toward, length)]);
                        if earlier { steps.push(Step::Typed(at(-1., 40. + rise), 5.)); }
                        if earlier { ("2 horizontal, 1 vertical, 4 length dimension", true) }
                        else { ("1 horizontal, 1 vertical, 3 length dimension", true) }
                    }
                };
                OLD_CLOSE_ORDER.set(matches!(case, OldCue));
                let d = &mut app.s.editor.as_mut().unwrap().drawing;
                *d = Drawing::default();
                d.set_reach(8. / 3.29, false);
                for &s in &steps { assert_eq!(step(d, s), Effect::Preview, "{cell} {s:?}"); }
                let drawn = d.corners.clone();
                let read = closing_cue(d, start);
                let cue = app.on_curve_status(read.2.clone());
                let d = &mut app.s.editor.as_mut().unwrap().drawing;
                let effect = if close == Close::Click { step(d, Step::P(start)) } else { d.close() };
                let receipt = d.commit(&mut doc, id, effect);
                OLD_CLOSE_ORDER.set(false);
                let doc = saved(&doc);
                let mut bad = close_claims(&doc, id, &drawn, &read, close == Close::Click, &receipt);
                // All three typed lengths store as 30. The circle touches the vertical at
                // height 40, so the swing takes up just the rise.
                let swing = matches!(case, Swing);
                let end = if swing { at(0., 40.) } else { *drawn.last().unwrap() };
                let mut words = format!("Segment {} mm, vertical, {} corners. A click here closes the outline", n(distance(start, end)), drawn.len());
                let mut expected = format!("Outline added: {made}");
                if origin { expected.push_str(", 1 coincident with the origin"); }
                if swing {
                    // The cue predicts a swing. At contact it would cost the typed 30.
                    let by = format!("{} mm to ({}, {})", n(rise), n(end[0]), n(end[1]));
                    words.push_str(&format!(" and moves the last corner {by}"));
                }
                if refused { expected.push_str(". The closing side is less than 0.001 mm off vertical and was not squared"); }
                if cue != words || read.1 != Some(Axis::Vertical) || distance(read.0, end) > 1e-9 {
                    bad.push(format!("cue {cue:?} from {:?}, want {words:?} from {end:?}", read.0));
                }
                if receipt != expected { bad.push(format!("receipt {receipt:?}, want {expected:?}")); }
                let got = outline_corners(&doc, id);
                if !same_corners(&got, &drawn) { bad.push(format!("saved {got:?}, want {drawn:?}")); }
                if swing { bad.extend(contact(&doc, id, origin, &[30., 50., 30.])); }
                let axis = direction_on(&doc, id, *drawn.last().unwrap(), start);
                if axis != (!refused).then_some(Axis::Vertical) { bad.push(format!("closing direction {axis:?}")); }
                let g = doc.sketch_geometry(id).unwrap();
                let lengths: Vec<_> = g.constraints.iter().filter_map(|(_, c)| match c { Constraint::Length(_, l) => Some(*l), _ => None }).collect();
                let wanted: &[f64] = match case { Tied(_) => &[], Earlier => &[35., 40., 30., 5.], Swing | OldCue => &[30., 40., 30.] };
                if lengths != wanted { bad.push(format!("saved lengths {lengths:?}, want {wanted:?}")); }
                println!("{cell} cue {cue:?} receipt {receipt:?} saved {got:?}");
                if !bad.is_empty() { failures.push(format!("{cell}: {}", bad.join(" / "))); }
            }
        }
    }
    assert_eq!(cells, 40);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// A 45-degree return just within (c)'s bound. The base rounds up to 30 in the
/// document. Trading the diagonal then moves the top by more than the cue predicts.
#[test]
fn n182_the_trade_must_also_leave_the_corners_where_drawn() {
    let mut failures = Vec::new();
    for close in [Close::Click, Close::Return] {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let steps = [Step::P([0., 0.]), Step::TypedAngle(29.99999951, 0.), Step::TypedAngle(42.425906197, 135.)];
        let (receipt, drawn, read) = draw_steps(&mut doc, id, &steps, close);
        let doc = saved(&doc);
        let got = outline_corners(&doc, id);
        println!("{close:?} {read:?} {receipt:?} {drawn:?} saved {got:?}");
        let mut bad = close_claims(&doc, id, &drawn, &read, close == Close::Click, &receipt);
        assert_eq!(read.2, "Segment 30 mm, vertical, 3 corners");
        let want = "Outline added: 1 horizontal, 2 length dimension, 1 angle dimension, 1 coincident with the origin. The closing side is 0.001 degrees off vertical and was not squared";
        if receipt != want { bad.push(format!("receipt {receipt:?}, want {want:?}")); }
        if !same_corners(&got, &drawn) || length_on(&doc, id, got[1], got[2]).map(|p| p.1) != Some(42.425906) {
            bad.push(format!("expected the drawn triangle and its diagonal, saved {got:?}"));
        }
        if !bad.is_empty() { failures.push(format!("Trade {close:?}: {}", bad.join(" / "))); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// An old point need not belong to a side. Compare two actual solved copies with
/// identical new corners and only that point displaced, across the rounding edge.
#[test]
fn n182_the_check_includes_points_off_the_chain() {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let point = doc.sketch_add_point(id, [10., 10.], &[]).unwrap();
    let before = crate::features::sketch(&doc, id).unwrap();
    let mut copy = doc.build_snapshot();
    let mut d = Drawing::default();
    for p in [[0., 0.], [30., 0.], [30., 40.], [0., 40.]] {
        assert_eq!(step(&mut d, Step::P(p)), Effect::Preview);
    }
    let effect = d.close();
    let chain = d.completed.as_ref().unwrap().relations(&effect).chain.unwrap();
    d.commit(&mut copy, id, effect);
    for (delta, stays) in [(0.0003, true), (0.0004, false)] {
        copy.sketch_move_point(id, point, [10. + delta, 10. + delta]).unwrap();
        let file = saved(&copy);
        assert_eq!(chain.stayed(before, crate::features::sketch(&file, id).unwrap()), stays);
    }
}

#[test]
fn n191_a_closing_click_cannot_move_the_other_end_of_an_old_line() {
    use super::super::stay_tests::{open, hover, press};
    let (mut cx, mut app, id) = open();
    let doc = &mut app.s.doc;
    // The old line slides between a horizontal and a vertical guide.
    // Squaring the close takes up less than a millionth at its near end,
    // moving its far end by thousandths. No new corner gives that away.
    let rise = 0.007f64;
    let start = [30. - (900. - rise * rise).sqrt(), 40.];
    let tip = [30., 40. + rise];
    let (h, _) = fixed_line(doc, id, [-20., 40.], [10., 40.]);
    let (v, _) = fixed_line(doc, id, [30., 20.], [30., 60.]);
    let line = doc.sketch_add_curve(id, LooseCurve::Line { a: SketchPoint::At(start), b: SketchPoint::At(tip) }).unwrap();
    let g = doc.sketch_geometry(id).unwrap();
    let point = |p| g.points.iter().find(|q| q.1 == p).unwrap().0;
    doc.sketch_constrain_many(id, &[Constraint::PointOn(point(start), h), Constraint::PointOn(point(tip), v), Constraint::Length(line, 30.)]).unwrap();
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    d.set_reach(8. / 3.29, false);
    assert_eq!(d.place(start, 0.1, Placement { point: Some(point(start)), free: false }), Effect::Preview);
    for p in [[-30., 40.], [-30., 0.], [0., 0.]] { assert_eq!(step(d, Step::P(p)), Effect::Preview); }
    let cue = hover(&mut cx, &mut app, start);
    let receipt = press(&mut cx, &mut app, start, false);
    let file = saved(&app.s.doc);
    let sk = crate::features::sketch(&file, id).unwrap();
    println!("cue {cue:?} receipt {receipt:?} points {:?}", sk.points);
    assert_eq!(cue, "Segment 40 mm, vertical, 4 corners. A click here closes the outline");
    let after = sk.points.iter().find(|p| p.0 == point(tip)).unwrap().1;
    assert!(reads_as_nothing(distance(tip, after)), "old tip moved from {tip:?} to {after:?}");
    assert_eq!(receipt, "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident with the origin. The closing side is less than 0.001 mm off vertical and was not squared");
}

/// The unsquared close has one free angle, plus two translations away
/// from the origin. A vertical with all lengths held fixes the angle too.
fn contact(doc: &Document, id: ItemId, origin: bool, expected: &[f64]) -> Vec<String> {
    let mut bad = Vec::new();
    let g = doc.sketch_geometry(id).unwrap();
    let vertical = g.constraints.iter().any(|(_, c)| *c == Constraint::Vertical(g.curves[expected.len()].0));
    let want = 2 * usize::from(!origin) + usize::from(!vertical);
    let got = doc.sketch_state(id).unwrap().freedom;
    if got != want { bad.push(format!("freedom {got}, with all lengths {want}")); }
    let dim = g.constraints.iter().find(|(_, c)| matches!(c, Constraint::Length(k, _) if *k == g.curves[1].0)).unwrap().0;
    let mut edit = doc.build_snapshot();
    edit.sketch_set_dimension(id, dim, 50.).unwrap();
    let edit = saved(&edit);
    let edited = edit.sketch_geometry(id).unwrap();
    let at = |k| edited.points.iter().find(|p| p.0 == k).unwrap().1;
    for (i, &mm) in expected.iter().enumerate() {
        let (a, b) = edited.curves[i].1.ends().unwrap();
        let got = distance(at(a), at(b));
        if (got - mm).abs() > 1e-6 { bad.push(format!("first edit: side {} measures {got}, want {mm}", i + 1)); }
    }
    bad
}

#[test]
fn n191_the_reviewers_first_edit_keeps_both_return_lengths() {
    let mut failures = Vec::new();
    for (row, close, short, by) in [
        (410, Close::Return, false, "0.003"), (410, Close::Click, false, "0.003"),
        (410, Close::Return, true, "0.001"), (406, Close::Return, false, "0.172"), (409, Close::Return, false, "0.045"),
    ] {
        let (x, w, h, back, last) = if short { (109., 10., 42., 8., 2.) } else { (80., 35., 42.135, 5., 30.) };
        let cell = format!("row {row}, Alt {last}, {close:?}");
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        // The reviewer's Front view has its origin at (650,450), 3.29 px/mm.
        // The Alt pointer has x = 300 throughout.
        let steps = [Step::P([x, -30.]), Step::Typed([x + 6., -30.], w), Step::Typed([x + w, -24.], h),
            Step::Typed([x + w - 3., h - 30.], back), Step::TypedFree([-350. / 3.29, f64::from(450 - row) / 3.29], last)];
        let (receipt, drawn, cue) = draw_steps(&mut doc, id, &steps, close);
        let doc = saved(&doc);
        let mut bad = close_claims(&doc, id, &drawn, &cue, close == Close::Click, &receipt);
        bad.extend(contact(&doc, id, false, &[w, 50., back, last]));
        let n = crate::fields::show_number;
        if cue.2 != format!("Segment {h} mm, vertical, 5 corners") || n(distance(cue.0, drawn[4])) != by {
            bad.push(format!("cue {cue:?}, drawn {drawn:?}, want move {by}"));
        }
        if !same_corners(&outline_corners(&doc, id), &drawn) { bad.push(format!("corners moved from {drawn:?}")); }
        let off = if row == 406 { "0.001 degrees" } else { "less than 0.001 mm" };
        let want = format!("Outline added: 2 horizontal, 1 vertical, 4 length dimension. The closing side is {off} off vertical and was not squared");
        if receipt != want { bad.push(format!("receipt {receipt:?}, want {want:?}")); }
        if !bad.is_empty() { failures.push(format!("{cell}: {}", bad.join(" / "))); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn n191_exact_contact_also_keeps_the_length_on_a_free_side() {
    let mut failures = Vec::new();
    for earlier in [false, true] {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let mut steps = vec![Step::P([80., -30.]), Step::Typed([86., -30.], 35.), Step::Typed([115., -24.], 42.)];
        if earlier {
            steps.extend([Step::TypedFree([110., 12.], 30.), Step::Typed([79., 12.], 5.)]);
        } else {
            steps.extend([Step::Typed([110., 12.], 5.), Step::TypedFree([80., 12.], 30.)]);
        }
        let (receipt, drawn, cue) = draw_steps(&mut doc, id, &steps, Close::Click);
        let doc = saved(&doc);
        let mut bad = close_claims(&doc, id, &drawn, &cue, true, &receipt);
        let want = if earlier { [35., 50., 30., 5.] } else { [35., 50., 5., 30.] };
        bad.extend(contact(&doc, id, false, &want));
        if !receipt.ends_with("was not squared") { bad.push(receipt); }
        if !bad.is_empty() { failures.push(format!("earlier {earlier}: {}", bad.join(" / "))); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn n191_a_click_without_a_relation_summary_still_says_the_close_was_refused() {
    let note = format!(". {}", unsquared_receipt([10., 10.], [10.0000009, 50.], Axis::Vertical));
    for (name, prefix) in [("Outline", "Added closed outline"), ("Path", "Path added")] {
        assert_eq!(added(name, "", &note, ""),
            format!("{prefix}. The closing side is less than 0.001 mm off vertical and was not squared"));
    }
}

/// AM's second read. The first two sides are squared by the pointer.
/// The third has a typed angle, so increasing the base must increase its
/// projection by exactly the same amount, even at a nearly square heading.
#[test]
fn a_typed_angle_near_an_axis_still_holds_the_return_after_the_first_edit() {
    let mut failures = Vec::new();
    let mut cells = 0;
    let mut am = 0;
    for (width, height, turn, offset, origin, close) in angle_rows() {
        cells += 1;
        let heading = [180., 270., 0., 90.][turn] + offset;
        let label = format!("{width}x{height} {heading} origin {origin} {close:?}");
        let axis = if turn % 2 == 0 { Axis::Vertical } else { Axis::Horizontal };
        let rotate = |x: f64, y: f64| [[x, y], [-y, x], [-x, -y], [y, -x]][turn];
        let first = if origin { [0., 0.] } else { rotate(-70., -30.) };
        let at = |x, y| { let p = rotate(x, y); [first[0] + p[0], first[1] + p[1]] };
        let steps = [Step::P(first), Step::Typed(at(6., 0.), width),
            Step::Typed(at(width, 6.), height), Step::TypedAngle(width, heading)];
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let (receipt, drawn, cue) = draw_steps(&mut doc, id, &steps, close);
        let mut doc = saved(&doc);
        let mut bad = close_claims(&doc, id, &drawn, &cue, close == Close::Click, &receipt);
        let counts = if axis == Axis::Vertical { "1 horizontal, 2 vertical" } else { "2 horizontal, 1 vertical" };
        let tie = if origin { ", 1 coincident with the origin" } else { "" };
        let want = format!("Outline added: {counts}, 2 length dimension, 1 angle dimension{tie}. The length of Line 3, {width} mm, follows from the close and was not added");
        if receipt != want || cue.1 != Some(axis) { bad.push(format!("cue {:?}, receipt {receipt:?}", cue.2)); }

        let geometry = doc.sketch_geometry(id).unwrap();
        let base = geometry.constraints.iter().find_map(|&(key, c)|
            (c == Constraint::Length(geometry.curves[0].0, width)).then_some(key))
            .unwrap_or_else(|| panic!("{label}: no base dimension, {receipt}"));
        for change in [0., 2.] {
            let span = width + change;
            if change != 0. {
                doc.sketch_set_dimension(id, base, span).unwrap();
                doc = saved(&doc);
            }
            let g = doc.sketch_geometry(id).unwrap();
            let p = |i: usize| g.points[i].1;
            let freedom = doc.sketch_state(id).unwrap().freedom;
            let want_freedom = if origin { 0 } else { 2 };
            let direction = direction_on(&doc, id, p(3), p(0));
            let sizes: Vec<_> = g.constraints.iter().filter_map(|(_, c)| match c {
                Constraint::Length(_, mm) => Some(*mm), _ => None,
            }).collect();
            // Measure relative to the saved start: a free rectangle may translate.
            // The corner angle is stored to a millionth of a degree.
            let delta = (offset / solid_engine::SMALLEST_ANGLE).round() * solid_engine::SMALLEST_ANGLE;
            let rise = height - span * delta.to_radians().tan();
            let relative = |i: usize| [p(i)[0] - p(0)[0], p(i)[1] - p(0)[1]];
            if freedom != want_freedom || direction != Some(axis) || sizes != [span, height]
                || distance(relative(1), rotate(span, 0.)) > 1e-6 || distance(relative(2), rotate(span, height)) > 1e-6
                || distance(relative(3), rotate(0., rise)) > 1e-6 {
                bad.push(format!("base {span}: freedom {freedom}, direction {direction:?}, lengths {sizes:?}, corners {:?}", g.points));
            }
            // The two rotations and offsets from AM's 272 changed rows.
            if turn < 2 && [5., 12.5, 40., 120., 200.].contains(&height) && (offset.abs() == 1e-6f64.to_degrees() ||
                (offset.abs() == 1e-4f64.to_degrees() && width == 5. && height >= 120.)) {
                if change == 0. { am += 1; }
                println!("AM {label} {span} {:?} {receipt} {freedom} {:?} {:?}", cue.2, g.points, g.constraints);
            }
        }
        if !bad.is_empty() { failures.push(format!("{label}: {}", bad.join(" / "))); }
    }
    assert_eq!((cells, am), (2688, 272));
    println!("checked {cells} angle cells including {am} from AM");
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

fn angle_rows() -> Vec<(f64, f64, usize, f64, bool, Close)> {
    // AM's grid plus the rectangles, long closes and window sizes in these tables.
    let grid = [5., 30., 200.].into_iter().flat_map(|w| [5., 12.5, 40., 120., 200.].map(|h| (w, h)));
    let mut rows = Vec::new();
    for (width, height) in grid.chain([(20., 10.), (1000., 500.), (30., 100.), (30., 1000.), (35., 42.135), (10., 42.)]) {
        for turn in 0..4 {
            for hair in [1e-6f64.to_degrees(), 1e-5f64.to_degrees(), 1e-4f64.to_degrees(), 0.0001] {
                for offset in [-hair, hair] {
                    for origin in [true, false] {
                        for close in [Close::Return, Close::Click] {
                            rows.push((width, height, turn, offset, origin, close));
                        }
                    }
                }
            }
        }
    }
    rows
}

/// A 2 mm link can turn at exact contact. The proposed trade is its
/// neighbour's 8 mm. At the origin neither end of the 8 has first-order
/// motion, but moving the far end of the 2 changes the 8.
#[test]
fn a_free_neighbour_can_change_a_return_whose_ends_look_fixed() {
    let mut failures = Vec::new();
    for first in [[0., 0.], [109., -30.]] {
        let at = |x, y| [first[0] + x, first[1] + y];
        for close in [Close::Return, Close::Click] {
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let steps = [Step::P(first), Step::Typed(at(6., 0.), 10.), Step::Typed(at(10., 6.), 42.),
                Step::Typed(at(4., 42.), 8.), Step::TypedFree(at(-4., 42.), 2.)];
            let (receipt, drawn, cue) = draw_steps(&mut doc, id, &steps, close);
            let doc = saved(&doc);
            let mut bad = close_claims(&doc, id, &drawn, &cue, close == Close::Click, &receipt);
            bad.extend(contact(&doc, id, first == [0., 0.], &[10., 50., 8., 2.]));
            if !receipt.ends_with("was not squared") { bad.push(receipt); }
            if !bad.is_empty() { failures.push(format!("{first:?} {close:?}: {}", bad.join(" / "))); }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A clicked height leaves a real freedom beside the translations. It
/// changes neither the base nor the projection of the angled return.
#[test]
fn a_free_height_keeps_the_typed_angle_trade() {
    for first in [[0., 0.], [-70., -30.]] {
        let at = |x, y| [first[0] + x, first[1] + y];
        for close in [Close::Return, Close::Click] {
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let steps = [Step::P(first), Step::Typed(at(6., 0.), 30.), Step::P(at(30., 40.)), Step::TypedAngle(30., 179.9999)];
            let (receipt, drawn, cue) = draw_steps(&mut doc, id, &steps, close);
            let doc = saved(&doc);
            let bad = close_claims(&doc, id, &drawn, &cue, close == Close::Click, &receipt);
            assert!(bad.is_empty(), "{bad:?}");
            assert!(receipt.ends_with("The length of Line 3, 30 mm, follows from the close and was not added"), "{receipt}");
            assert_eq!(doc.sketch_state(id).unwrap().freedom, if first == [0., 0.] { 1 } else { 3 });
        }
    }
}

/// N-209. The sketch from AM's window, with the chain starting either on a
/// curve or away from everything. Count just Return, without the test-only
/// replay that checks taking a trial gives the same bytes as a fresh edit.
fn trading_close(arcs: bool, n: usize, tied: bool) -> (Document, ItemId, String, usize) {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut first = Step::P([-70., -30.]);
    for k in 0..n {
        let x = 200. + 9. * (k % 9) as f64;
        let y = 60. + 9. * (k / 9) as f64;
        let a = SketchPoint::At([x + 3., y]);
        let b = SketchPoint::At([x, y + 3.]);
        let curve = if arcs {
            LooseCurve::Arc { center: SketchPoint::At([x, y]), start: a, end: b, clockwise: false }
        } else {
            LooseCurve::Line { a, b }
        };
        let c = doc.sketch_add_curve(id, curve).unwrap();
        if tied && k == n / 2 {
            let d = if arcs { 3. / 2_f64.sqrt() } else { 1.5 };
            first = Step::Tied([x + d, y + d], SketchTie::Curve(c));
        }
    }
    let mut drawing = Drawing::default();
    drawing.set_reach(8. / 3.29, false);
    for s in [first, Step::TypedAngle(30., 0.), Step::TypedAngle(40., 90.), Step::TypedAngle(30., 180.)] {
        assert_eq!(step(&mut drawing, s), Effect::Preview);
    }
    drawing.hover(*drawing.corners.last().unwrap());
    let effect = drawing.close();
    let (receipt, probes, calls) = routed(&mut drawing, &mut doc, id, effect, true);
    PROBES.set(probes);
    (doc, id, receipt, calls)
}

#[test]
fn a_trading_close_costs_the_same_number_of_solves_beside_free_curves() {
    // N-213. Count drag queries as well as whole-commit platform calls.
    // Untied straight lines take the Cartesian shortcut on each drag.
    for (arcs, tied, drags, total) in [(true, true, 14, 57), (true, false, 8, 18),
        (false, true, 12, 49), (false, false, 8, 8)] {
        for n in [5, 21, 63] {
            super::PROBES.set(0);
            let (_, _, receipt, calls) = trading_close(arcs, n, tied);
            assert!(receipt.ends_with("30 mm, follows from the close and was not added"), "{receipt}");
            assert_eq!((calls, super::PROBES.get()), (total, drags), "{n} curves, arcs {arcs}, tied {tied}");
        }
    }
}

#[test]
fn a_return_from_the_middle_of_arc_32_keeps_the_tie_and_trades_the_third_length() {
    let (doc, id, receipt, calls) = trading_close(true, 63, true);
    assert_eq!(receipt, "Outline added: 2 horizontal, 2 vertical, 1 coincident, 2 length dimension. The length of Line 3, 30 mm, follows from the close and was not added");
    let file = saved(&doc);
    let sk = crate::features::sketch(&file, id).unwrap();
    // Three points per free arc, then the rectangle starts at point 190.
    let relations: Vec<_> = sk.constraints.iter().map(|&(_, c)| c).collect();
    assert_eq!(relations, [
        Constraint::PointOn(190, 32),
        Constraint::Horizontal(64), Constraint::Vertical(65),
        Constraint::Horizontal(66), Constraint::Vertical(67),
        Constraint::Length(64, 30.), Constraint::Length(65, 40.),
    ]);
    assert_eq!(calls, 43 + 14);
}

/// The simultaneous displacement used to need a finer solve at 0.01 mm
/// beside two distant lines. Keep the same four free-height cases for drags.
#[test]
fn a_short_return_keeps_the_trade_when_a_probe_needs_a_finer_solve() {
    let k = 1. / 3000.;
    for first in [[0., 0.], [-70. * k, -30. * k]] {
        for close in [Close::Return, Close::Click] {
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            for i in 0..2 {
                let x = 500. + 7. * i as f64;
                doc.sketch_add_curve(id, LooseCurve::Line {
                    a: SketchPoint::At([x, 500.]), b: SketchPoint::At([x + 3., 520. + i as f64]),
                }).unwrap();
            }
            let at = |x: f64, y: f64| [first[0] + x * k, first[1] + y * k];
            let mut d = Drawing::default();
            d.set_reach(8. / 3.29 * k, false);
            for s in [Step::P(first), Step::Typed(at(6., 0.), 30. * k), Step::P(at(30., 40.)),
                Step::TypedAngle(30. * k, 180. - 1.7453e-6_f64.to_degrees())] {
                assert_eq!(step(&mut d, s), Effect::Preview);
            }
            let effect = if close == Close::Click {
                step(&mut d, Step::P(first))
            } else {
                d.hover(*d.corners.last().unwrap());
                d.close()
            };
            let receipt = d.commit(&mut doc, id, effect);
            assert!(receipt.ends_with("The length of Line 5, 0.01 mm, follows from the close and was not added"), "{receipt}");
            let file = saved(&doc);
            let sk = crate::features::sketch(&file, id).unwrap();
            assert!(sk.constraints.iter().any(|&(_, c)| c == Constraint::Vertical(6)));
            assert!(!sk.constraints.iter().any(|&(_, c)| matches!(c, Constraint::Length(5, _))));
        }
    }
}

#[path = "trade_tests.rs"]
mod trade_tests;

#[path = "close_worker_tests.rs"]
mod worker;
