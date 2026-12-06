//! Review T of trim2, findings 5 to 12, held as tests (trim2's second round).
use super::*;
use solid_model::{Kind, LooseCurve, SketchPoint::At, SketchRowDirection};

fn on(r: f64, degrees: f64) -> P2 {
    [r * degrees.to_radians().cos(), r * degrees.to_radians().sin()]
}
fn quarter(d: &mut Document, s: ItemId) -> u32 {
    d.sketch_add_path(s, on(10., 0.), &[Segment::Arc { through: on(10., 45.), to: on(10., 90.) }], &[]).unwrap()[0]
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Base {
    Line,
    Arc,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tie {
    /// The stem's end Point on the base.
    PointOn,
    /// The stem tangent to the base there, its end Point on it.
    Tangent,
    /// The stem's end Coincident with the base's end.
    Coincident,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Span,
    End,
    Beyond,
}

/// Ruling B: a meeting is a place both curves pass through, between their ends. A relation
/// ties the stem's end to the base on its span, at its end, or beyond it; either curve is
/// clicked. Beyond, nothing meets: Trim refuses and changes nothing (finding 5).
#[test]
fn a_relation_beyond_a_curve_makes_no_meeting_and_one_on_it_does() {
    let mut failed = Vec::new();
    let mut count = 0;
    for base in [Base::Line, Base::Arc] {
        for tie in [Tie::PointOn, Tie::Tangent, Tie::Coincident] {
            for place in [Place::Span, Place::End, Place::Beyond] {
                // A Coincident with an end is at the end only; Tangent between lines is none.
                if tie == Tie::Coincident && place != Place::End || tie == Tie::Tangent && base == Base::Line {
                    continue;
                }
                for click_base in [true, false] {
                    count += 1;
                    let (mut d, s) = part();
                    let (b, at, normal, click_away) = match base {
                        Base::Line => {
                            let b = line(&mut d, s, [0., 0.], [10., 0.]);
                            let x = match place { Place::Span => 5., Place::End => 10., Place::Beyond => 20. };
                            (b, [x, 0.], [0., 1.], [2., 0.])
                        }
                        Base::Arc => {
                            let b = quarter(&mut d, s);
                            let a = match place { Place::Span => 45., Place::End => 90., Place::Beyond => 180. };
                            (b, on(10., a), on(1., a), on(10., 20.))
                        }
                    };
                    // The stem leaves the base square to it, or along it for a tangent.
                    let way = if tie == Tie::Tangent { [-normal[1], normal[0]] } else { normal };
                    // A tangent stem is drawn a little off, as by hand, for the relations to solve.
                    let (start, tip) = if tie == Tie::Tangent {
                        ([at[0] + 0.05 * normal[0], at[1] + 0.05 * normal[1]], [at[0] + 8. * way[0] + 0.2 * normal[0], at[1] + 8. * way[1] + 0.2 * normal[1]])
                    } else {
                        (at, [at[0] + 8. * way[0], at[1] + 8. * way[1]])
                    };
                    let stem = line(&mut d, s, start, tip);
                    let foot = ends(&d, s, stem).0;
                    let relation = match tie {
                        Tie::PointOn | Tie::Tangent => PointOn(foot, b),
                        Tie::Coincident => {
                            let (p, q) = ends(&d, s, b);
                            let end = if (xy(&d, s, p)[0] - at[0]).hypot(xy(&d, s, p)[1] - at[1]) < 1e-6 { p } else { q };
                            Coincident(foot, end)
                        }
                    };
                    d.sketch_constrain(s, relation).unwrap();
                    if tie == Tie::Tangent {
                        d.sketch_constrain(s, Tangent(stem, b)).unwrap();
                    }
                    let before = d.to_json();
                    let (clicked, click) = if click_base {
                        (b, click_away)
                    } else {
                        (stem, [at[0] + 4. * way[0], at[1] + 4. * way[1]])
                    };
                    let name = format!("{base:?} {tie:?} {place:?}, {} clicked", if click_base { "base" } else { "stem" });
                    let outcome = checked_trim(&mut d, s, clicked, click);
                    let why = match (place, &outcome) {
                        (Place::Beyond, Ok(r)) => Some(format!("cut where nothing meets: {r}")),
                        (Place::Beyond, Err(e)) if !e.contains("meets no other curve") => Some(format!("refused in other words: {e}")),
                        (Place::Beyond, Err(_)) if d.to_json() != before => Some("a refusal changed the sketch".into()),
                        (Place::Span | Place::End, Err(e)) => Some(format!("refused a real meeting: {e}")),
                        (Place::Span, Ok(_)) if click_base && curve(&d, s, b).is_none() => Some("the base went whole".into()),
                        _ => None,
                    };
                    if let Some(why) = why {
                        let finding = if place == Place::Beyond { " (finding 5)" } else { "" };
                        failed.push(format!("{name}{finding}: {why}"));
                    }
                }
            }
        }
    }
    assert_eq!(count, 22);
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}

/// Finding 10: a point on an arc's circle beyond the arc stays on it, whichever piece went.
#[test]
fn a_point_on_the_circle_of_an_arc_stays_on_it_when_another_piece_goes() {
    let (mut d, s) = part();
    let arc = quarter(&mut d, s);
    let q = d.sketch_add_point(s, on(10., 180.), &[]).unwrap();
    let tie = d.sketch_constrain(s, PointOn(q, arc)).unwrap();
    let p = on(10., 45.);
    line(&mut d, s, [p[0], 3.], [p[0], 12.]);
    let receipt = checked_trim(&mut d, s, arc, on(10., 75.)).unwrap();
    assert_eq!(receipt, "Trimmed Arc 1 between Line 1 and its end. Every relation and dimension stays.");
    assert!(geometry(&d, s).constraints.contains(&(tie, PointOn(q, arc))));
    assert_eq!(freedom(&d, s), freedom(&Document::from_json(&d.to_json()).unwrap(), s));
}

fn guide_of(d: &Document, s: ItemId, k: u32) -> bool {
    let Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
    sk.is_construction(k)
}

/// Finding 9, and ruling J of the third round: the receipt names a Sketch Row or Ring that is
/// no longer one that can be edited, and says what is left of the relations that tied its
/// curves, as the saved document holds them. Lines and circles, source and copy, cut whole
/// and cut in part, row and ring.
#[test]
fn the_receipt_names_a_row_or_ring_the_cut_ends_and_what_is_left_of_its_ties() {
    let mut cells = 0;
    for ring in [false, true] {
        for round in [false, true] {
            for source in [true, false] {
                for whole in [false, true] {
                    // Trim never takes a whole circle: it is cut where it meets two curves.
                    if round && whole {
                        continue;
                    }
                    cells += 1;
                    let (mut d, s) = part();
                    let c = if round { circle(&mut d, s, [15., 0.], 4.) } else { line(&mut d, s, [10., 0.], [30., 0.]) };
                    let before: Vec<u32> = geometry(&d, s).constraints.iter().map(|r| r.0).collect();
                    let copies = if ring {
                        let o = d.sketch_datum(s, solid_model::SketchDatum::Origin).unwrap();
                        d.sketch_ring(s, &[c], 3, o).unwrap()
                    } else {
                        d.sketch_row(s, &[c], 3, 20., SketchRowDirection::Y).unwrap()
                    };
                    let ties: Vec<(u32, Constraint)> =
                        geometry(&d, s).constraints.into_iter().filter(|r| !before.contains(&r.0)).collect();
                    let target = if source { c } else { copies[0] };
                    let names: Vec<(u32, String)> =
                        std::iter::once(c).chain(copies.iter().copied()).map(|k| (k, d.sketch_curve_name(s, k).unwrap())).collect();
                    let name_of = |k: u32| names.iter().find(|n| n.0 == k).unwrap().1.clone();
                    let receipt = match curve(&d, s, target).unwrap() {
                        Curve::Circle { center, radius } => {
                            let p = xy(&d, s, center);
                            if !whole {
                                let x = p[0] + 0.8 * radius;
                                line(&mut d, s, [x, p[1] - 1.05 * radius], [x, p[1] + 1.05 * radius]);
                            }
                            checked_trim(&mut d, s, target, [p[0] + radius, p[1]])
                        }
                        Curve::Line { a, b } => {
                            let (u, v) = (xy(&d, s, a), xy(&d, s, b));
                            let m = [(u[0] + v[0]) / 2., (u[1] + v[1]) / 2.];
                            // A cutter across its middle, or across its end so that it goes whole.
                            let n = [(v[1] - u[1]) / 4., (u[0] - v[0]) / 4.];
                            let at = if whole { u } else { m };
                            line(&mut d, s, [at[0] + n[0], at[1] + n[1]], [at[0] - n[0], at[1] - n[1]]);
                            checked_trim(&mut d, s, target, [(u[0] + m[0]) / 2., (u[1] + m[1]) / 2.])
                        }
                        _ => unreachable!(),
                    };
                    let cell = format!("ring {ring} round {round} source {source} whole {whole}");
                    let receipt = receipt.unwrap_or_else(|e| panic!("{cell}: {e}"));
                    let now = geometry(&d, s).constraints;
                    let (kind, word) = if ring { ("Sketch Ring", "ring") } else { ("Sketch Row", "row") };
                    let opening = format!("{kind} 1 is no longer a {word} that can be edited: ");
                    let said = &receipt[receipt.find(&opening).unwrap_or_else(|| panic!("{cell}: {receipt}")) + opening.len()..];
                    assert!(!said.contains("equal sizes"), "{cell}: {said}");
                    if std::env::var("SHOW_RECEIPTS").is_ok() {
                        eprintln!("RECEIPT {cell}: {said}");
                    }
                    // What the saved document holds: the points the pattern's surviving
                    // relations name, and the ends of its guides.
                    let guides: Vec<u32> = geometry(&d, s)
                        .curves
                        .iter()
                        .map(|c| c.0)
                        .filter(|&k| k > c && !copies.contains(&k) && k < copies.iter().max().unwrap() + 100 && guide_of(&d, s, k))
                        .collect();
                    let points = |k: u32| -> Vec<u32> {
                        match curve(&d, s, k).unwrap() {
                            Curve::Circle { center, .. } => vec![center],
                            Curve::Arc { center, start, end, .. } => vec![center, start, end],
                            Curve::Line { a, b } => vec![a, b],
                        }
                    };
                    let mut placed: Vec<u32> = guides.iter().flat_map(|&g| points(g)).collect();
                    for t in ties.iter().filter(|t| now.iter().any(|r| r.0 == t.0)) {
                        placed.extend(t.1.operands().0);
                    }
                    let mut held = Vec::new();
                    let mut loose = Vec::new();
                    for k in std::iter::once(c).chain(copies.iter().copied()).filter(|&k| curve(&d, s, k).is_some()) {
                        let name = name_of(k);
                        if points(k).iter().all(|p| placed.contains(p)) { held.push(name) } else { loose.push(name) }
                    }
                    let list = |names: &[String]| match names {
                        [] => String::new(),
                        [one] => one.clone(),
                        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
                    };
                    let verb = if loose.len() == 1 { "is" } else { "are" };
                    let expected = match (held.is_empty(), loose.is_empty()) {
                        (true, true) => "none of its curves is left.".to_owned(),
                        (true, false) => format!("its ties no longer fully place {}.", list(&loose)),
                        (false, true) => format!("its ties still fully place {}.", list(&held)),
                        (false, false) => format!("its ties still fully place {}. {} {verb} no longer fully placed by them.", list(&held), list(&loose)),
                    };
                    assert!(said.starts_with(&expected), "{cell}: {said} / {expected}");
                    if whole {
                        assert!(said.ends_with(&format!(" {} went.", name_of(target))), "{cell}: {said}");
                    }
                    // Cut in part, the curve cut is not said to be placed.
                    if !whole {
                        let name = name_of(target);
                        assert!(loose.contains(&name), "{cell}: {said}");
                    }
                    let Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() };
                    assert!(sk.sketch_pattern(c).is_none(), "{cell}: the definition went, as the receipt says");
                    if !round && !whole && source {
                        // The reviewer's lines: 10, 20, 20 after the cut; no word of equal sizes.
                        let lengths: Vec<f64> = std::iter::once(c)
                            .chain(copies.iter().copied())
                            .map(|k| {
                                let (a, b) = ends(&d, s, k);
                                let (u, v) = (xy(&d, s, a), xy(&d, s, b));
                                (v[0] - u[0]).hypot(v[1] - u[1])
                            })
                            .collect();
                        assert!(lengths.iter().any(|l| (l - 10.).abs() < 1e-6), "{cell}: {lengths:?}");
                    }
                }
            }
        }
    }
    assert_eq!(cells, 12);
}

/// Finding 12: a centreline cuts as a drawn curve does and is never itself cut; clicked, it
/// is refused in words.
#[test]
fn a_centreline_cuts_and_is_not_cut() {
    let (mut d, s) = part();
    let l = line(&mut d, s, [-10., 0.], [10., 0.]);
    let g = d.sketch_add_curve(s, LooseCurve::Line { a: At([0., -10.]), b: At([0., 10.]) }).unwrap();
    let before = d.to_json();
    let refusal = checked_trim(&mut d, s, g, [0., 3.]).unwrap_err();
    assert_eq!(refusal, "Line 2 is construction geometry: it marks where Trim cuts and is not cut itself. Click a drawing curve to trim.");
    assert_eq!(d.to_json(), before);
    let receipt = checked_trim(&mut d, s, l, [3., 0.]).unwrap();
    assert!(receipt.starts_with("Trimmed Line 1 between Line 2 and its end."), "{receipt}");
    let (a, b) = ends(&d, s, l);
    assert!((xy(&d, s, a)[0] - -10.).abs() < 1e-9 && xy(&d, s, b)[0].abs() < 1e-9);
    assert!(curve(&d, s, g).is_some_and(|c| c.ends().is_some()));
}

/// Finding 12 of the first review, and ruling 3 of the fourth round: two cutter ends held by
/// Coincident are not welded by the cut. The cut line ends at one of them; the Coincident and
/// both cutters stay as they were.
#[test]
fn a_coincident_between_cutter_ends_stays_and_the_cut_welds_nothing() {
    let (mut d, s) = part();
    let l = line(&mut d, s, [-10., 0.], [10., 0.]);
    let up = line(&mut d, s, [0., 0.], [0., 8.]);
    let down = line(&mut d, s, [0., 0.], [0., -8.]);
    let (p, q) = (ends(&d, s, up).0, ends(&d, s, down).0);
    let k = d.sketch_constrain(s, Coincident(p, q)).unwrap();
    let receipt = checked_trim(&mut d, s, l, [5., 0.]).unwrap();
    assert!(geometry(&d, s).constraints.contains(&(k, Coincident(p, q))), "{receipt}");
    assert_eq!(ends(&d, s, up).0, p);
    assert_eq!(ends(&d, s, down).0, q);
    let (a, b) = ends(&d, s, l);
    assert!([a, b].contains(&p) || [a, b].contains(&q), "the cut line ends at a cutter's end: {receipt}");
    assert!(receipt.ends_with(" Every relation and dimension stays."), "{receipt}");
}

/// Ruling 2 of the fourth round: a later cut that takes a piece whole takes with it what that
/// piece held, and hands nothing to the piece beside it; the receipt names both. A semicircle
/// cut in the middle, then the piece holding its diameter cut whole: the diameter and the Equal
/// between the pieces go, named, and the other piece is said to be no longer held by the Equal.
/// A sloping line Parallel to another, cut in the middle, then its retained piece cut whole:
/// the Parallel goes with it, named; the other piece keeps the ties the first cut wrote.
#[test]
fn a_later_cut_takes_with_it_what_the_piece_held_and_hands_nothing_on() {
    let (mut d, s) = part();
    let a = d.sketch_add_path(s, on(10., 0.), &[Segment::Arc { through: on(10., 90.), to: on(10., 180.) }], &[]).unwrap()[0];
    let size = d.sketch_constrain(s, Diameter(a, 20.)).unwrap();
    line(&mut d, s, [6., 2.], [6., 13.]);
    line(&mut d, s, [-4., 2.], [-4., 13.]);
    checked_trim(&mut d, s, a, [0., 10.]).unwrap();
    let rounds: Vec<u32> = geometry(&d, s).curves.iter().filter(|c| matches!(c.1, Curve::Arc { .. })).map(|c| c.0).collect();
    assert_eq!(rounds.len(), 2);
    // The longer survivor, on the left, keeps the id and the diameter; it goes whole.
    let longer = *rounds.iter().find(|&&k| xy(&d, s, ends(&d, s, k).1)[0] < -9.).unwrap();
    assert_eq!(longer, a);
    let shorter = *rounds.iter().find(|&&k| k != longer).unwrap();
    let receipt = checked_trim(&mut d, s, longer, on(10., 160.)).unwrap();
    assert!(!geometry(&d, s).constraints.iter().any(|&(k, _)| k == size), "{receipt}");
    assert!(receipt.contains("Diameter 1 = 20 mm (Arc 1 went whole: it met nothing between its ends)"), "{receipt}");
    assert!(receipt.contains(&format!("Arc 2 is no longer held by Equal: Arc 1, Arc 2.")), "{receipt}");
    assert!(!geometry(&d, s).constraints.iter().any(|&(_, c)| c.operands().1.contains(&shorter) && matches!(c, Diameter(..) | Radius(..))));

    let (mut d, s) = part();
    let l = line(&mut d, s, [0., 0.], [40., 20.]);
    let guide = line(&mut d, s, [0., 30.], [20., 40.]);
    let parallel = d.sketch_constrain(s, Parallel(l, guide)).unwrap();
    line(&mut d, s, [10., -10.], [10., 20.]);
    line(&mut d, s, [20., -10.], [20., 30.]);
    checked_trim(&mut d, s, l, [15., 7.5]).unwrap();
    let on_slope = |d: &Document, k: u32| {
        matches!(curve(d, s, k), Some(Curve::Line { a, b }) if [a, b].iter().all(|&p| (xy(d, s, p)[1] - xy(d, s, p)[0] / 2.).abs() < 1e-6))
    };
    let pieces: Vec<u32> = geometry(&d, s).curves.iter().map(|c| c.0).filter(|&k| on_slope(&d, k)).collect();
    assert_eq!(pieces.len(), 2, "{pieces:?}");
    line(&mut d, s, [40., 20.], [40., 30.]);
    let other = *pieces.iter().find(|&&k| k != l).unwrap();
    let ties: Vec<_> = geometry(&d, s).constraints.into_iter().filter(|&(_, c)| c.operands().1.contains(&other)).collect();
    let receipt = checked_trim(&mut d, s, l, [30., 15.]).unwrap();
    assert!(curve(&d, s, l).is_none(), "{receipt}");
    assert!(!geometry(&d, s).constraints.iter().any(|&(k, _)| k == parallel), "{receipt}");
    assert!(receipt.contains("Parallel: Line 1, Line 2 (Line 1 went whole: it met nothing between its ends)"), "{receipt}");
    // What the other piece keeps: what it had that named nothing that went.
    for (k, c) in ties {
        let gone = c.operands().1.contains(&l);
        assert_eq!(geometry(&d, s).constraints.contains(&(k, c)), !gone, "{c:?}: {receipt}");
    }
}

/// Ruling A(b): a cut at a touch that cannot share an end is saved as Tangent at the point,
/// under file version 45 (43 was this branch's own before `main` took 44, and stays
/// refused); this build reads and writes both kinds, and an older version does not read the
/// new one.
#[test]
fn a_tangent_at_a_point_is_saved_under_its_own_file_version() {
    let (mut d, s) = part();
    let c = circle(&mut d, s, [0., 0.], 10.);
    let l = line(&mut d, s, [-20., 10.], [20., 10.]);
    line(&mut d, s, [-5., -20.], [-5., 20.]);
    d.sketch_constrain(s, Tangent(l, c)).unwrap();
    let plain = d.to_json();
    assert!(plain.contains(r#""type": "tangent""#) && !plain.contains("tangent_at"));
    let version = |text: &str| text.split(r#""version": "#).nth(1).unwrap().split(|c: char| !c.is_ascii_digit()).next().unwrap().parse::<u64>().unwrap();
    assert!(version(&plain) < 45, "a file without the new kind keeps its version");
    let receipt = checked_trim(&mut d, s, l, [-12., 10.]).unwrap();
    assert!(receipt.starts_with("Trimmed Line 1 between its end and Line 2."), "{receipt}");
    // The touch at (0, 10) is now inside the piece kept; cut there.
    let receipt = checked_trim(&mut d, s, l, [-2., 10.]).unwrap();
    assert!(receipt.starts_with("Trimmed Line 1 between Line 2 and Circle 1."), "{receipt}");
    let g = geometry(&d, s);
    let at: Vec<_> = g.constraints.iter().filter(|(_, r)| matches!(r, TangentAt(..))).collect();
    assert_eq!(at.len(), 1, "{:?}", g.constraints);
    assert_eq!(freedom(&d, s), freedom(&Document::from_json(&d.to_json()).unwrap(), s));
    let text = d.to_json();
    assert_eq!(version(&text), 45);
    assert!(text.contains(r#""type": "tangent_at""#));
    let reopened = Document::from_json(&text).unwrap();
    assert_eq!(reopened.to_json(), text, "the same bytes");
    assert!(reopened.open_notes().is_empty());
    for v in [44, 43, 42] {
        let older = text.replacen(r#""version": 45"#, &format!(r#""version": {v}"#), 1);
        assert!(Document::from_json(&older).is_err(), "version {v} does not know Tangent at a point");
    }
    let own = text.replacen(r#""version": 45"#, r#""version": 43"#, 1);
    assert!(Document::from_json(&own).err().unwrap().contains("does not read file version 43"));
    // The tangency holds through a change: the circle grows and the piece follows.
    let size = d.sketch_constrain(s, Diameter(c, 20.)).unwrap();
    d.sketch_set_dimension(s, size, 24.).unwrap();
    let (a, b) = ends(&d, s, l);
    let o = xy(&d, s, centre(&d, s, c));
    let (p, q) = (xy(&d, s, a), xy(&d, s, b));
    let (touch, far) = if ((p[0] - o[0]).hypot(p[1] - o[1]) - 12.).abs() < 1e-6 { (p, q) } else { (q, p) };
    assert!(((touch[0] - o[0]).hypot(touch[1] - o[1]) - 12.).abs() < 1e-6, "the piece's end stays on the grown circle");
    let dot = (far[0] - touch[0]) * (touch[0] - o[0]) + (far[1] - touch[1]) * (touch[1] - o[1]);
    assert!(dot.abs() < 1e-6, "and the piece stays tangent there: {dot}");
}

/// Ruling C (finding 8): Trim changes only the clicked curve. The cutter stays one curve with
/// its length, its Parallel and every relation; its overhang goes when it is clicked.
#[test]
fn the_cutter_stays_one_curve_with_its_length_and_relations() {
    let (mut d, s) = part();
    let l = line(&mut d, s, [0., 0.], [20., 0.]);
    let cut = line(&mut d, s, [5., -4.], [5., 6.]);
    let other = line(&mut d, s, [30., -4.], [30., 6.]);
    let size = d.sketch_constrain(s, Length(cut, 10.)).unwrap();
    let parallel = d.sketch_constrain(s, Parallel(cut, other)).unwrap();
    let before = curve(&d, s, cut).unwrap();
    let receipt = checked_trim(&mut d, s, l, [2., 0.]).unwrap();
    assert_eq!(receipt, "Trimmed Line 1 between its end and Line 2. Every relation and dimension stays.");
    assert_eq!(curve(&d, s, cut), Some(before), "the cutter is the same curve");
    assert_eq!(geometry(&d, s).curves.len(), 3);
    let g = geometry(&d, s);
    assert!(g.constraints.contains(&(size, Length(cut, 10.))) && g.constraints.contains(&(parallel, Parallel(cut, other))));
    let (a, _) = ends(&d, s, l);
    assert!(g.constraints.contains(&(*g.constraints.iter().find(|c| c.1 == PointOn(a, cut)).map(|c| &c.0).unwrap(), PointOn(a, cut))));
    assert_eq!(freedom(&d, s), freedom(&Document::from_json(&d.to_json()).unwrap(), s));
    // The cutter's overhang below the line goes when it is clicked.
    let receipt = checked_trim(&mut d, s, cut, [5., -2.]).unwrap();
    assert!(receipt.starts_with("Trimmed Line 2 between its end and Line 1."), "{receipt}");
    assert!(receipt.contains("Length 1 = 10 mm (the length of Line 2, which was cut)"), "{receipt}");
}
