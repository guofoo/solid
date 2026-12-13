//! The cost and truth of a traded length (N-213).
use super::*;

fn component_close(n: usize, anchor: bool) -> (Document, ItemId, String, usize, usize) {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let start = [-70., -30.];
    let mut first = Step::P(start);
    // The four free rectangle points are the whole component at n = 4.
    // A separate arc keeps the general solver in use in every row.
    doc.sketch_add_curve(id, LooseCurve::Arc {
        center: SketchPoint::At([500., 500.]), start: SketchPoint::At([503., 500.]),
        end: SketchPoint::At([500., 503.]), clockwise: false,
    }).unwrap();
    if n > 4 {
        let p = doc.sketch_add_point(id, start, &[]).unwrap();
        first = Step::Tied(start, SketchTie::Point(p));
        let mut prev = p;
        for k in 1..n - 4 {
            let tip = [start[0] - 4. * k as f64, start[1] - (k % 2) as f64];
            let next = doc.sketch_add_point(id, tip, &[]).unwrap();
            doc.sketch_add_curve(id, LooseCurve::Line {
                a: SketchPoint::Existing(prev), b: SketchPoint::Existing(next),
            }).unwrap();
            prev = next;
        }
        if anchor {
            doc.sketch_constrain(id, Constraint::Fix(p)).unwrap();
        }
    }
    let mut d = Drawing::default();
    d.set_reach(8. / 3.29, false);
    for s in [first, Step::TypedAngle(30., 0.), Step::TypedAngle(40., 90.), Step::TypedAngle(30., 180.)] {
        assert_eq!(step(&mut d, s), Effect::Preview);
    }
    d.hover(*d.corners.last().unwrap());
    let effect = d.close();
    let (receipt, probes, calls) = routed(&mut d, &mut doc, id, effect, true);
    (doc, id, receipt, probes, calls)
}

#[test]
fn two_drags_per_free_point_up_to_the_budget() {
    for n in [4, 8, 16, 32] {
        let (_, _, receipt, probes, calls) = component_close(n, false);
        assert!(receipt.ends_with("follows from the close and was not added"), "{receipt}");
        assert_eq!(probes, 2 * n);
        assert_eq!(calls, 10 + 2 * n);
    }
}

#[test]
fn over_budget_keeps_the_typed_length_and_says_so() {
    let (doc, id, receipt, probes, _) = component_close(33, false);
    assert!(receipt.ends_with("The closing side is less than 0.001 mm off vertical and was not squared"), "{receipt}");
    let file = saved(&doc);
    let sk = crate::features::sketch(&file, id).unwrap();
    let sides = &sk.outlines.last().unwrap().1;
    assert!(sk.constraints.iter().any(|&(_, c)| c == Constraint::Length(sides[2], 30.)));
    assert!(!sk.constraints.iter().any(|&(_, c)| c == Constraint::Vertical(sides[3])));
    assert_eq!(probes, 0);
}

#[test]
fn a_fixed_joint_does_not_charge_another_mechanism_to_the_trade() {
    let (doc, id, receipt, probes, _) = component_close(40, true);
    assert!(receipt.ends_with("follows from the close and was not added"), "{receipt}");
    let file = saved(&doc);
    let sk = crate::features::sketch(&file, id).unwrap();
    let sides = &sk.outlines.last().unwrap().1;
    assert!(sk.constraints.iter().any(|&(_, c)| c == Constraint::Vertical(sides[3])));
    assert_eq!(probes, 0);
}

// AM's fourth read. A side's length can change at second order when
// several points have to move together. Build the actual trial with the
// closing direction present and that length absent.
fn unrelated_lines(doc: &mut Document, id: ItemId, extra: usize) {
    for i in 0..extra {
        let x = 500. + 7. * i as f64;
        line(doc, id, SketchPoint::At([x, 500.]), SketchPoint::At([x + 3., 520. + i as f64]));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion { Slide, Turn, First }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape { Neighbour, Rim }

fn line(doc: &mut Document, id: ItemId, a: SketchPoint, b: SketchPoint) -> (u32, u32, u32) {
    let c = doc.sketch_add_curve(id, LooseCurve::Line { a, b }).unwrap();
    let g = doc.sketch_geometry(id).unwrap();
    let (p, q) = g.curves.iter().find(|x| x.0 == c).unwrap().1.ends().unwrap();
    (c, p, q)
}

fn constrain(doc: &mut Document, id: ItemId, c: Constraint) {
    if let Err(e) = doc.sketch_constrain(id, c) { panic!("constraint {c:?} refused: {e}"); }
}

/// A rigid body hung on point `p` (an existing point, at `pp`): returns its points, `p` first.
/// Slide: a staircase of horizontal and vertical lines of 3 mm, up and to the left (it cannot
/// turn). Turn: points triangulated to `p` and the pivot `q` (at `qp`) by lengths alone.
fn add_body(doc: &mut Document, id: ItemId, kind: Motion, m: usize, p: u32, pp: P2, q: Option<(u32, P2)>) -> Vec<u32> {
    let mut body = vec![p];
    let mut prev = (p, pp);
    for k in 1..m {
        match (kind, q) {
            (Motion::Turn, Some((q, qp))) => {
                let a = (15. + 150. * k as f64 / m as f64).to_radians();
                let r = 3. + 0.4 * k as f64;
                let at = [qp[0] + r * a.cos(), qp[1] + r * a.sin()];
                let (c1, _, rk) = line(doc, id, SketchPoint::Existing(q), SketchPoint::At(at));
                constrain(doc, id, Constraint::Length(c1, r));
                let (c2, _, _) = line(doc, id, SketchPoint::Existing(prev.0), SketchPoint::Existing(rk));
                constrain(doc, id, Constraint::Length(c2, distance(prev.1, at)));
                body.push(rk);
                prev = (rk, at);
            }
            _ => {
                let horizontal = k % 2 == 1;
                let at = if horizontal { [prev.1[0] - 3., prev.1[1]] } else { [prev.1[0], prev.1[1] + 3.] };
                let (c, _, rk) = line(doc, id, SketchPoint::Existing(prev.0), SketchPoint::At(at));
                constrain(doc, id, if horizontal { Constraint::Horizontal(c) } else { Constraint::Vertical(c) });
                constrain(doc, id, Constraint::Length(c, 3.));
                body.push(rk);
                prev = (rk, at);
            }
        }
    }
    body
}

struct TrialSketch {
    doc: Document,
    id: ItemId,
    first: usize,
    side: usize,
    far: u32,
    pivot: P2,
}

/// Build the trial. Free neighbour: 10 right, 42 up, 8 left (the candidate, side 3), a 2 mm link
/// with no direction to P, the return to the start held vertical. Rim contact: 30 right (the
/// candidate, side 1), 40 up, a 30 mm link with no direction to P, the return vertical. The body
/// hangs on P; for Turn its pivot is the link's near end. First: P lifted 1 mm off the contact
/// (the link no longer horizontal), so the candidate changes at first order with the body's slide.
fn trial(shape: Shape, kind: Motion, m: usize, extra: usize, tied: bool) -> TrialSketch {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let o = if tied { [0., 0.] } else { [-70., -30.] };
    let at = |x: f64, y: f64| [o[0] + x, o[1] + y];
    let (q_at, p_at, c1_at, link) = match (shape, kind) {
        (Shape::Neighbour, Motion::First) => (at(3f64.sqrt(), 42.), at(0., 43.), at(10., 0.), 2.),
        (Shape::Neighbour, _) => (at(2., 42.), at(0., 42.), at(10., 0.), 2.),
        (Shape::Rim, Motion::First) => (at(899f64.sqrt(), 40.), at(0., 41.), at(899f64.sqrt(), 0.), 30.),
        (Shape::Rim, _) => (at(30., 40.), at(0., 40.), at(30., 0.), 30.),
    };
    // The body first (older than the chain), then the unrelated free curves, then the chain.
    let mut pre_q = None;
    let mut body = Vec::new();
    if m >= 2 {
        let p = doc.sketch_add_point(id, p_at, &[]).unwrap();
        if kind == Motion::Turn {
            let q = doc.sketch_add_point(id, q_at, &[]).unwrap();
            pre_q = Some(q);
            body = add_body(&mut doc, id, kind, m, p, p_at, Some((q, q_at)));
        } else {
            body = add_body(&mut doc, id, kind, m, p, p_at, None);
        }
    }
    unrelated_lines(&mut doc, id, extra);
    let first = crate::features::sketch(&doc, id).unwrap().curves.len();
    let pt = |k: Option<u32>, p: P2| k.map(SketchPoint::Existing).unwrap_or(SketchPoint::At(p));
    let p_pre = body.first().copied();
    let side = match shape {
        Shape::Neighbour => {
            let (s1, c0, c1) = line(&mut doc, id, SketchPoint::At(at(0., 0.)), SketchPoint::At(at(10., 0.)));
            let (s2, _, c2) = line(&mut doc, id, SketchPoint::Existing(c1), SketchPoint::At(at(10., 42.)));
            let (s3, _, c3) = line(&mut doc, id, SketchPoint::Existing(c2), pt(pre_q, q_at));
            let (s4, _, p) = line(&mut doc, id, SketchPoint::Existing(c3), pt(p_pre, p_at));
            let (s5, _, _) = line(&mut doc, id, SketchPoint::Existing(p), SketchPoint::Existing(c0));
            if tied { constrain(&mut doc, id, Constraint::Fix(c0)); }
            for c in [Constraint::Horizontal(s1), Constraint::Length(s1, 10.), Constraint::Vertical(s2), Constraint::Length(s2, 42.),
                Constraint::Horizontal(s3), Constraint::Length(s4, link), Constraint::Vertical(s5)] { constrain(&mut doc, id, c); }
            if body.is_empty() { body = vec![p]; }
            2
        }
        Shape::Rim => {
            let (s1, c0, c1) = line(&mut doc, id, SketchPoint::At(at(0., 0.)), SketchPoint::At(c1_at));
            let (s2, _, c2) = line(&mut doc, id, SketchPoint::Existing(c1), pt(pre_q, q_at));
            let (s3, _, p) = line(&mut doc, id, SketchPoint::Existing(c2), pt(p_pre, p_at));
            let (s4, _, _) = line(&mut doc, id, SketchPoint::Existing(p), SketchPoint::Existing(c0));
            if tied { constrain(&mut doc, id, Constraint::Fix(c0)); }
            for c in [Constraint::Horizontal(s1), Constraint::Vertical(s2), Constraint::Length(s2, 40.),
                Constraint::Length(s3, link), Constraint::Vertical(s4)] { constrain(&mut doc, id, c); }
            if body.is_empty() { body = vec![p]; }
            0
        }
    };
    TrialSketch { doc, id, first, side, far: *body.last().unwrap(), pivot: q_at }
}

/// Independently move the far point 0.5 mm along its slide or tangent
/// and measure the candidate side with all the other relations in force.
fn can_change(b: &TrialSketch, turn: bool) -> bool {
    let g = b.doc.sketch_geometry(b.id).unwrap();
    let at = |p| g.points.iter().position(|q| q.0 == p).unwrap();
    let (a, z) = g.curves[b.first + b.side].1.ends().unwrap();
    let (i, j) = (at(a), at(z));
    let length = distance(g.points[i].1, g.points[j].1);
    let p = g.points[at(b.far)].1;
    let dir = if turn {
        let d = distance(p, b.pivot);
        [(b.pivot[1] - p[1]) / d, (p[0] - b.pivot[0]) / d]
    } else { [0., 1.] };
    [0.5, -0.5].into_iter().any(|step| {
        let mut moved = g.clone();
        let to = [p[0] + step * dir[0], p[1] + step * dir[1]];
        moved.solve_in_place(Some((b.far, to))).is_ok()
            && (distance(moved.points[i].1, moved.points[j].1) - length).abs() > solid_engine::SMALLEST_LENGTH
    })
}

#[test]
fn a_body_sliding_or_turning_at_contact_keeps_the_length() {
    let mut wrong = Vec::new();
    for tied in [true, false] {
        for shape in [Shape::Neighbour, Shape::Rim] {
            for motion in [Motion::Slide, Motion::Turn, Motion::First] {
                for extra in [0, 3] {
                    for m in [1, 2, 3, 4, 5, 8, 13, 21, 34] {
                        let b = trial(shape, motion, m, extra, tied);
                        let sk = crate::features::sketch(&b.doc, b.id).unwrap();
                        let state = b.doc.sketch_state(b.id).unwrap();
                        let chain = super::super::Chain {
                            typed: vec![], corners: vec![], far_corners: vec![1; sk.curves.len() - b.first],
                        };
                        let ties = if tied { vec![DrawRelation::Fix(0)] } else { vec![] };
                        let cell = format!("{shape:?} {motion:?} m={m} tied={tied} extra={extra}");
                        assert!(can_change(&b, motion == Motion::Turn && m > 1), "{cell}");
                        if chain.length_follows(sk, state, &ties, b.first, b.side) { wrong.push(cell); }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} false trades of 216: {wrong:?}", wrong.len());
}

/// A 2 mm Alt link carries the entire staircase. Dragging it vertically
/// changes the span the last typed side must cover to reach the axis.
#[test]
fn the_line_tool_keeps_the_staircase_return_length() {
    let mut wrong = Vec::new();
    for start in [[0., 0.], [-70., -30.]] {
        for extra in [0, 3] {
            for m in [3, 5, 9, 13, 21, 35] {
                let mut steps = vec![Step::P(start), Step::TypedFree([start[0] + 4., start[1]], 2.)];
                let mut p = [start[0] + 2., start[1]];
                for k in 0..m - 2 {
                    let axis = 1 - k % 2;
                    let mut toward = p;
                    toward[axis] += 6.;
                    steps.push(Step::Typed(toward, 3.));
                    p[axis] += 3.;
                }
                let span = p[0] - start[0];
                steps.push(Step::Typed([p[0] - 6., p[1]], span));
                for close in [Close::Return, Close::Click] {
                    let mut doc = Document::new();
                    let id = doc.add_sketch(Plane::Xy);
                    unrelated_lines(&mut doc, id, extra);
                    let (receipt, _, _) = draw_steps(&mut doc, id, &steps, close);
                    let file = saved(&doc);
                    let sk = crate::features::sketch(&file, id).unwrap();
                    let sides = &sk.outlines.last().unwrap().1;
                    assert_eq!(sides.len(), m + 1);
                    let has = |c| sk.constraints.iter().any(|&(_, r)| r == c);
                    if !receipt.ends_with("was not squared") || has(Constraint::Vertical(sides[m]))
                        || !has(Constraint::Length(sides[m - 1], span)) {
                        wrong.push(format!("{start:?} extra={extra} m={m} {close:?}: {receipt}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong returns of 48: {wrong:?}", wrong.len());
}

// At contact the first corner can slide horizontally only at second order.
// The clicked run to the fixed point leaves its x free. Across the outline
// that x sets the typed 18 mm return if its Length gives way to Vertical.
fn neighbour_return(links: usize) {
    use SketchPoint::{At, Existing};
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let start = [2., 42.];
    let point = if links == 0 {
        let centre = doc.sketch_add_point(id, [10., 42.], &[DrawRelation::Fix(0)]).unwrap();
        let rim = doc.sketch_add_curve(id, LooseCurve::Circle { center: Existing(centre), radius: 8. }).unwrap();
        let (guide, _) = fixed_line(&mut doc, id, [0., 50.], [30., 50.]);
        let tip = doc.sketch_add_point(id, [10., 50.], &[]).unwrap();
        constrain(&mut doc, id, Constraint::PointOn(tip, rim));
        constrain(&mut doc, id, Constraint::PointOn(tip, guide));
        let p = doc.sketch_add_point(id, start, &[]).unwrap();
        constrain(&mut doc, id, Constraint::PointOn(p, rim));
        p
    } else {
        let x = 2. - 8. * links as f64;
        let (guide, _) = fixed_line(&mut doc, id, [x, 30.], [x, 60.]);
        let (first, p, mut tip) = line(&mut doc, id, At(start), At([-6., 42.]));
        constrain(&mut doc, id, Constraint::Length(first, 8.));
        let mut last = first;
        for i in 1..links {
            let (next, _, q) = line(&mut doc, id, Existing(tip), At([-6. - 8. * i as f64, 42.]));
            constrain(&mut doc, id, Constraint::Parallel(next, last));
            constrain(&mut doc, id, Constraint::Equal(next, last));
            tip = q;
            last = next;
        }
        constrain(&mut doc, id, Constraint::PointOn(tip, guide));
        p
    };
    let fixed = doc.sketch_add_point(id, [12., 42.], &[DrawRelation::Fix(0)]).unwrap();
    let steps = [Step::Tied(start, SketchTie::Point(point)), Step::Tied([12., 42.], SketchTie::Point(fixed)),
        Step::TypedAngle(8., 0.), Step::TypedAngle(42., 270.), Step::TypedAngle(18., 180.)];
    let (receipt, _, _) = draw_steps(&mut doc, id, &steps, Close::Return);
    let file = saved(&doc);
    let sk = crate::features::sketch(&file, id).unwrap();
    let sides = &sk.outlines.last().unwrap().1;
    assert!(sk.constraints.iter().any(|&(_, c)| c == Constraint::Length(sides[3], 18.)), "{receipt}");
    assert!(receipt.ends_with("was not squared"), "{receipt}");
    assert!(!sk.constraints.iter().any(|&(_, c)| c == Constraint::Vertical(sides[4])));
}

#[test]
fn neighbour_through_a_free_radius() { neighbour_return(0); }
#[test]
fn neighbour_through_a_construction_link() { neighbour_return(1); }
#[test]
fn neighbour_through_a_parallel_equal_arm() { neighbour_return(10); }

#[test]
// A mechanism check at the coordinate limit, not a designer's example.
// Only the outward drag fails. The length really does follow here.
fn a_refused_drag_at_the_coordinate_limit_alone_declines_the_trade() {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let start = [-70., -30.];
    let (_, p, tip) = line(&mut doc, id, SketchPoint::At(start), SketchPoint::At([100_000_000., -30.]));
    let steps = [Step::Tied(start, SketchTie::Point(p)), Step::TypedAngle(30., 0.),
        Step::TypedAngle(40., 90.), Step::TypedAngle(30., 180.)];
    let (receipt, _, _) = draw_steps(&mut doc, id, &steps, Close::Return);
    let file = saved(&doc);
    let sk = crate::features::sketch(&file, id).unwrap();
    assert!(receipt.ends_with("was not squared"), "{receipt}");
    let sides = &sk.outlines.last().unwrap().1;
    let mut trial = sk.geometry();
    let length = trial.constraints.iter_mut().find(|(_, c)| *c == Constraint::Length(sides[2], 30.)).unwrap();
    length.1 = Constraint::Vertical(sides[3]);
    let step = 16. * (60. * solid_engine::SMALLEST_LENGTH).sqrt();
    // Replay the trade. Only the outward probe of the neighbour fails.
    let state = trial.inspect(None).unwrap();
    let mut refused = vec![];
    for &(id, [x, y]) in &trial.points {
        if !state.free_points.contains(&id) { continue; }
        for to in [[x + step, y], [x, y + step]] {
            if trial.probe_points((id, to)).is_err() { refused.push((id, to)); }
        }
    }
    assert_eq!(refused, [(tip, [100_000_000. + step, -30.])]);
}
