//! N-228. A failure here can mean the platform solver now loses rank
//! differently near a flat tangent arc and radius_limit no longer predicts
//! it. Inspect the actual committed constraints before changing the bound.
use super::super::{relations::COUNTING, tangent::NO_LIMIT};
use super::*;
use solid_engine::Plane;
use solid_model::{SketchDatum, SketchTie};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Horizontal,
    Vertical,
    Sized,
    Heading,
    SizedVertical,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Anchor {
    Origin,
    Free,
    Corner,
    Fixed,
    Circle,
}
#[derive(Clone, Copy, Debug, PartialEq)]
// Direct tests the preceding side, the next three put it two sides back.
// Also keep AP's unequal legs, large cap and three-side chains.
enum After {
    Direct,
    Line,
    Tangent,
    ThreePoint,
    ShortLeg,
    LongLeg,
    LargeCap,
    ThreeSides,
    ArcThenLine,
}
#[derive(Clone, Copy, Debug)]
struct Case {
    hold: Hold,
    length: f64,
    start: Anchor,
    plane: Plane,
    after: After,
}

struct Chain {
    doc: Document,
    id: ItemId,
    drawing: Drawing,
    first: usize,
    from: P2,
    unit: P2,
}

impl Case {
    fn chain(self) -> Chain {
        let mut doc = Document::new();
        let id = doc.add_sketch(self.plane);
        let mut d = Drawing::default();
        let mut at = Placement::default();
        let a = match self.start {
            Anchor::Origin => [0., 0.],
            Anchor::Free => [17.3, 9.1],
            Anchor::Corner => {
                doc.sketch_add(id, Outline::Rect { center: [5., 5.], size: [10., 10.] }).unwrap();
                at.point = Some(doc.sketch_geometry(id).unwrap().points.iter().find(|p| p.1 == [10., 10.]).unwrap().0);
                [10., 10.]
            }
            Anchor::Fixed => {
                let p = doc.sketch_add_point(id, [10., 10.], &[]).unwrap();
                doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
                at.point = Some(p);
                [10., 10.]
            }
            Anchor::Circle => {
                doc.sketch_add(id, Outline::Circle { center: [10. + self.length, 30.], radius: 20. }).unwrap();
                [10., 10.]
            }
        };
        assert_eq!(d.place(a, 0.01, at), Effect::Preview);
        let l = self.length;
        let placed = match self.hold {
            Hold::Horizontal | Hold::Vertical => {
                let (run, axis) = if self.hold == Hold::Horizontal {
                    ([l, 0.], SketchDatum::HorizontalAxis)
                } else {
                    ([0., l], SketchDatum::VerticalAxis)
                };
                let ties = match self.start {
                    Anchor::Origin => vec![SketchTie::Axis(axis)],
                    Anchor::Circle => vec![SketchTie::Curve(1)],
                    _ => vec![],
                };
                d.place_tied([a[0] + run[0], a[1] + run[1]], 0.01, Placement::default(), ties)
            }
            Hold::Sized => {
                d.hover([a[0] + l, a[1]]);
                d.typed(&l.to_string())
            }
            // Line takes a heading only together with a length.
            Hold::Heading => d.typed(&format!("{l} 37")),
            Hold::SizedVertical => d.typed(&format!("{l} 90")),
        };
        assert_eq!(placed, Effect::Preview);
        let b = d.last_corner().unwrap();
        let span = distance(a, b);
        let unit = [(b[0] - a[0]) / span, (b[1] - a[1]) / span];
        let left = [-unit[1], unit[0]];
        let tip = [b[0] + 20. * left[0], b[1] + 20. * left[1]];
        match self.after {
            After::Direct => {}
            After::ShortLeg => assert_eq!(d.click([b[0], b[1] + 3.], 0.01), Effect::Preview),
            After::LongLeg => {
                d.hover([b[0], b[1] + 30.]);
                assert_eq!(d.typed("3000"), Effect::Preview);
            }
            After::LargeCap => {
                d.arc();
                assert_eq!(d.click([b[0] + 40., b[1] + 2.], 0.01), Effect::Preview);
            }
            After::Line | After::ThreeSides => assert_eq!(d.click(tip, 0.01), Effect::Preview),
            After::Tangent | After::ThreePoint | After::ArcThenLine => {
                if self.after == After::Tangent {
                    d.arc();
                } else {
                    d.three_point_arc();
                }
                assert_eq!(d.click(tip, 0.01), Effect::Preview);
                if self.after != After::Tangent {
                    let through = [b[0] + 10. * (unit[0] + left[0]), b[1] + 10. * (unit[1] + left[1])];
                    assert_eq!(d.click(through, 0.01), Effect::Preview);
                }
            }
        }
        if matches!(self.after, After::ThreeSides | After::ArcThenLine) {
            assert_eq!(d.click([tip[0] - 20., tip[1]], 0.01), Effect::Preview);
        }
        // Measure each offset in the actual final tangent frame.
        let from = d.last_corner().unwrap();
        let p = d.corners[d.corners.len() - 2];
        let v = match *d.segments.last().unwrap() {
            Segment::Line { .. } => [from[0] - p[0], from[1] - p[1]],
            Segment::Arc { through, .. } => {
                let (c, cw) = solid_engine::arc_center(p, through, from).unwrap();
                let sign = if cw { -1. } else { 1. };
                [sign * (c[1] - from[1]), sign * (from[0] - c[0])]
            }
        };
        let len = v[0].hypot(v[1]);
        d.arc();
        Chain {
            first: doc.sketch_geometry(id).unwrap().curves.len(),
            doc,
            id,
            from,
            unit: [v[0] / len, v[1] / len],
            drawing: d,
        }
    }
}

#[derive(Debug, PartialEq)]
struct Kept {
    rows: Vec<Constraint>,
    freedom: usize,
}

impl Chain {
    fn click(&self, off: f64, unlimited: bool) -> Option<Drawing> {
        let [x, y] = self.from;
        let [u, v] = self.unit;
        let end = [x + 20. * u - off * v, y + 20. * v + off * u];
        let mut d = self.drawing.clone();
        d.hover(end);
        NO_LIMIT.set(unlimited);
        let cue = d.status();
        let effect = d.click(end, 0.01);
        NO_LIMIT.set(false);
        match effect {
            Effect::Say(why) => {
                assert_eq!(cue, "No tangent arc here. Choose an end farther from the tangent line");
                assert_eq!(why, cue);
                assert!(d.tangent_armed());
                assert_eq!(d.segments, self.drawing.segments);
                assert_eq!(d.corners, self.drawing.corners);
                assert_eq!(d.placements.len(), self.drawing.placements.len());
                assert_eq!(d.tangent_arcs, self.drawing.tangent_arcs);
                None
            }
            Effect::Preview => {
                assert!(cue.starts_with("Arc tangent to "), "{cue}");
                assert_eq!(d.segments.len(), self.drawing.segments.len() + 1);
                Some(d)
            }
            _ => panic!("{effect:?}"),
        }
    }

    fn commit(&self, mut d: Drawing) -> Option<Kept> {
        let mut doc = self.doc.build_snapshot();
        let effect = d.escape();
        let before = doc.revision();
        // Skip only the test-only repeat solve of an already accepted trial.
        COUNTING.set(true);
        let _ = d.commit(&mut doc, self.id, effect);
        COUNTING.set(false);
        if doc.revision() == before {
            return None;
        }
        let g = doc.sketch_geometry(self.id).unwrap();
        let rows: Vec<_> = g.constraints.into_iter().map(|(_, c)| c).collect();
        // A chain with two arcs can already have a Tangent. Require the
        // actual new joint, not merely a Tangent somewhere in the file.
        let last = self.first + self.drawing.segments.len();
        let (k, Curve::Arc { start, .. }) = *g.curves.get(last)? else { return None };
        let (prev, before) = g.curves[last - 1];
        if before.ends()?.1 != start {
            return None;
        }
        let tangent = match before {
            Curve::Arc { .. } => Constraint::TangentAt(prev, k, start),
            _ => Constraint::Tangent(prev, k),
        };
        if !rows.contains(&tangent) {
            return None;
        }
        Some(Kept { rows, freedom: doc.sketch_state(self.id).unwrap().freedom })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct End {
    allowed: bool,
    whole: bool,
    rows: bool,
}

fn sweep(case: Case, chain: &Chain, sign: f64) -> usize {
    let reference = chain
        .commit(chain.click(sign, false).unwrap())
        .unwrap_or_else(|| panic!("missing reference joint {case:?} sign {sign}"));
    // The fixtures allocate curves consecutively, with no deletions.
    let side = chain.first as u32 + 1;
    let holds = match case.hold {
        Hold::Horizontal | Hold::Sized => reference.rows.contains(&Constraint::Horizontal(side)),
        Hold::Vertical | Hold::SizedVertical => reference.rows.contains(&Constraint::Vertical(side)),
        Hold::Heading => reference.rows.iter().any(|r| matches!(r, Constraint::Angle(_, k, 37.) if *k==side)),
    };
    if matches!(case.hold, Hold::Sized | Hold::SizedVertical | Hold::Heading) {
        assert!(reference.rows.contains(&Constraint::Length(side, case.length)), "{case:?} {reference:?}");
    }
    assert!(holds, "{case:?} {reference:?}");
    let sample = |off: f64| {
        let predicted = chain.click(sign * off, false);
        let raw = chain.click(sign * off, true);
        let got = raw.and_then(|d| chain.commit(d));
        let whole = got.as_ref() == Some(&reference);
        let allowed = predicted.is_some();
        if let Some(d) = predicted {
            let stored = chain.commit(d);
            assert_eq!(stored.as_ref(), Some(&reference), "unsafe {case:?} sign {sign} off {off}");
            assert!(whole, "build disagrees {case:?} sign {sign} off {off}: {got:?}");
        }
        End { allowed, whole, rows: got.is_some_and(|k| k.rows == reference.rows) }
    };
    let mut results = Vec::new();
    const PER_DECADE: i32 = 12;
    for k in 0..=6 * PER_DECADE {
        let off = 10f64.powf(-1. - f64::from(k) / f64::from(PER_DECADE));
        results.push((off, sample(off)));
    }
    // Also include the review's short-side failure and a round 40 m
    // radius example for the designer.
    for off in [0.012, 0.005] {
        results.push((off, sample(off)));
    }
    results.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Refine each transition on a logarithmic scale.
    for _ in 0..5 {
        let mut fine = Vec::new();
        for pair in results.windows(2) {
            if pair[0].1 != pair[1].1 {
                let off = (pair[0].0 * pair[1].0).sqrt();
                fine.push((off, sample(off)));
            }
        }
        results.extend(fine);
        results.sort_by(|a, b| b.0.total_cmp(&a.0));
    }
    // Precision can alternate between keeping and refusing an end, so
    // report the nearest sampled success. AP compared the rows alone.
    // Also compare freedoms: a stored row can have lost rank.
    let first = |f: fn(End) -> bool| {
        results.iter().rposition(|&(_, e)| f(e)).unwrap_or_else(|| panic!("no success {case:?} sign {sign}"))
    };
    let allowed = first(|e| e.allowed);
    let whole = first(|e| e.whole);
    let rows = first(|e| e.rows);
    assert!(allowed <= whole, "{case:?} sign {sign}");
    if case.start == Anchor::Origin
        && case.after == After::Direct
        && matches!(case.hold, Hold::Horizontal | Hold::Sized)
    {
        assert!(whole - allowed <= 2, "{case:?} {results:?}");
    }
    let x = results[allowed].0;
    let radius = |y: f64| (400. + y * y) / (2. * y);
    // Precision can alternate. Measure the smallest refused radius from
    // refused samples themselves, independently of the first accepted end.
    if let Some(&(off, end)) = results.iter().find(|(_, e)| !e.allowed) {
        println!("Refused R {:.6} off {off:.9} {case:?} sign {sign} whole {}", radius(off), end.whole);
    }
    println!(
        "{case:?} sign {sign} allowed {x:.6e} whole {:.6e} rows {:.6e} factors {:.3}/{:.3} R {:.3}",
        results[whole].0,
        results[rows].0,
        x / results[whole].0,
        x / results[rows].0,
        radius(x)
    );
    if case.after == After::Direct && case.hold == Hold::Heading && case.length == 30. {
        let (y, result) = results.iter().find(|(y, _)| *y == 0.005).unwrap();
        println!("37 degrees {:?} {:?} {sign} at {y} R {} {result:?}", case.start, case.plane, radius(*y));
    }
    results.len()
}

#[test]
fn limits() {
    let mut families = 0;
    let mut cells = 0;
    for hold in [Hold::Horizontal, Hold::Sized, Hold::Vertical, Hold::Heading, Hold::SizedVertical] {
        for length in [30., 0.3, 3., 300., 3000.] {
            for start in [Anchor::Origin, Anchor::Free, Anchor::Corner, Anchor::Fixed, Anchor::Circle] {
                if start == Anchor::Circle && hold != Hold::Horizontal {
                    continue;
                }
                for plane in [Plane::Xy, Plane::Xz, Plane::Yz] {
                    let extra =
                        [After::ShortLeg, After::LongLeg, After::LargeCap, After::ThreeSides, After::ArcThenLine];
                    let more = matches!(hold, Hold::Horizontal | Hold::Sized)
                        && matches!(start, Anchor::Origin | Anchor::Free);
                    for after in [After::Direct, After::Line, After::Tangent, After::ThreePoint]
                        .into_iter()
                        .chain(extra.into_iter().filter(|_| more))
                    {
                        let case = Case { hold, length, start, plane, after };
                        let chain = case.chain();
                        for sign in [1., -1.] {
                            cells += sweep(case, &chain, sign);
                            families += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(families, 3120);
    println!("{families} signed families, {cells} ends");
}
