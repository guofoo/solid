//! A Tangent at a point says three things and holds all three by itself (trim2, round four,
//! ruling 1): the point is on the first curve, the point is on the second, and the curves have
//! one direction there. This table asks, for every pairing of curves and every place of the
//! point (inside a span, at a curve's own end), whether the three equations are regular: from a
//! seed pulled off the touch, the solve puts the point back on both curves with one direction,
//! no relation is redundant, and the freedom is the count of unknowns less the count of
//! equations (the Jacobian has full row rank: no double root).
use solid_engine::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Line,
    Circle,
    Arc,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// The point lies inside the curve's span (a circle has no ends).
    Inside,
    /// The point is the curve's own end.
    End,
}

#[derive(Clone, Copy, Debug)]
enum Side {
    /// The round above the contact, centre (0, 5), radius 5.
    Upper,
    /// Below, touching the upper one from outside: centre (0, -3), radius 3.
    Lower,
    /// Inside the upper one, touching it from within: centre (0, 2), radius 2.
    Inner,
}

const P: PointId = 1;

struct Build {
    g: SketchGeometry,
    next: u32,
}

impl Build {
    fn point(&mut self, at: P2) -> PointId {
        self.next += 1;
        self.g.points.push((self.next, at));
        self.next
    }
    fn curve(&mut self, id: CurveId, kind: Kind, place: Place, side: Side) {
        let (centre, r) = match side {
            Side::Upper => ([0., 5.], 5.),
            Side::Lower => ([0., -3.], 3.),
            Side::Inner => ([0., 2.], 2.),
        };
        // The direction from the centre to the contact at the origin, and a quarter turn.
        let down = if centre[1] > 0. { -1. } else { 1. };
        let curve = match kind {
            Kind::Line => {
                let a = self.point([-10., 0.]);
                let b = if place == Place::End { P } else { self.point([10., 0.]) };
                Curve::Line { a, b }
            }
            Kind::Circle => Curve::Circle { center: self.point(centre), radius: r },
            Kind::Arc => {
                let center = self.point(centre);
                // Counter-clockwise from a quarter turn before the contact to a quarter turn after.
                let before = [centre[0] - r * down, centre[1]];
                let after = [centre[0] + r * down, centre[1]];
                let start = if place == Place::End { P } else { self.point(before) };
                let end = self.point(after);
                Curve::Arc { center, start, end, clockwise: false }
            }
        };
        self.g.curves.push((id, curve));
    }
}

fn at(g: &SketchGeometry, id: PointId) -> P2 {
    g.points.iter().find(|r| r.0 == id).unwrap().1
}

/// The distance from the contact to the curve, and the curve's direction there or its centre.
fn measure(g: &SketchGeometry, id: CurveId) -> (f64, Result<P2, P2>) {
    let p = at(g, P);
    match g.curves.iter().find(|r| r.0 == id).unwrap().1 {
        Curve::Line { a, b } => {
            let (a, b) = (at(g, a), at(g, b));
            let u = [b[0] - a[0], b[1] - a[1]];
            let l = u[0].hypot(u[1]);
            (((u[0] * (p[1] - a[1]) - u[1] * (p[0] - a[0])) / l).abs(), Ok([u[0] / l, u[1] / l]))
        }
        Curve::Circle { center, radius } => {
            let c = at(g, center);
            (((p[0] - c[0]).hypot(p[1] - c[1]) - radius).abs(), Err(c))
        }
        Curve::Arc { center, start, .. } => {
            let (c, s) = (at(g, center), at(g, start));
            let r = (s[0] - c[0]).hypot(s[1] - c[1]);
            (((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs(), Err(c))
        }
    }
}

/// How far the two curves are from one direction at the contact, in mm over the sketch.
fn turn(g: &SketchGeometry, first: Result<P2, P2>, second: Result<P2, P2>) -> f64 {
    let p = at(g, P);
    let radial = |c: P2| {
        let v = [p[0] - c[0], p[1] - c[1]];
        let l = v[0].hypot(v[1]);
        [v[0] / l, v[1] / l]
    };
    match (first, second) {
        (Ok(u), Err(c)) | (Err(c), Ok(u)) => {
            let n = radial(c);
            (u[0] * n[0] + u[1] * n[1]).abs()
        }
        (Err(c), Err(d)) => {
            let (n, m) = (radial(c), radial(d));
            (n[0] * m[1] - n[1] * m[0]).abs()
        }
        (Ok(_), Ok(_)) => unreachable!("a Tangent needs a round"),
    }
}

struct Cell {
    first: (Kind, Place, Side),
    second: (Kind, Place, Side),
}

/// Every pairing, by where the point lies on each curve, by the order the relation names them,
/// and (two rounds) touching from outside and from within. A circle has no end, a line touches
/// a round only from outside, and two lines are no Tangent: the rule that skips a cell.
fn cells() -> Vec<Cell> {
    let kinds = [Kind::Line, Kind::Circle, Kind::Arc];
    let places = [Place::Inside, Place::End];
    let mut out = Vec::new();
    for a in kinds {
        for b in kinds {
            if a == Kind::Line && b == Kind::Line {
                continue;
            }
            for pa in places {
                for pb in places {
                    if (a == Kind::Circle && pa == Place::End) || (b == Kind::Circle && pb == Place::End) {
                        continue;
                    }
                    let seconds: &[Side] = if a == Kind::Line || b == Kind::Line { &[Side::Upper] } else { &[Side::Lower, Side::Inner] };
                    for &sb in seconds {
                        // The line, if any, lies along the contact; the first round is the upper.
                        let (sa, sb) = if a == Kind::Line { (Side::Upper, Side::Upper) } else { (Side::Upper, sb) };
                        out.push(Cell { first: (a, pa, sa), second: (b, pb, sb) });
                    }
                }
            }
        }
    }
    out
}

fn build(cell: &Cell, with_tangent: bool) -> SketchGeometry {
    let mut b = Build { g: SketchGeometry::default(), next: P };
    b.g.points.push((P, [0., 0.]));
    let (ka, pa, sa) = cell.first;
    let (kb, pb, sb) = cell.second;
    b.curve(1, ka, pa, sa);
    b.curve(2, kb, pb, sb);
    if with_tangent {
        b.g.constraints.push((1, Constraint::TangentAt(1, 2, P)));
    }
    b.g
}

/// Unknowns less the curves' own equations less the relation's equations, counted by hand:
/// two per point, one radius per round, an arc's two ends on its circle; the Tangent at a point
/// gives one direction and one point-on for each curve the point is not an end of.
fn expected_freedom(cell: &Cell) -> usize {
    let g = build(cell, false);
    let rounds = g.curves.iter().filter(|r| !matches!(r.1, Curve::Line { .. })).count();
    let arcs = g.curves.iter().filter(|r| matches!(r.1, Curve::Arc { .. })).count();
    let point_on = [cell.first.1, cell.second.1].iter().filter(|&&p| p == Place::Inside).count();
    2 * g.points.len() + rounds - 2 * arcs - 1 - point_on
}

#[test]
fn a_tangent_at_a_point_holds_its_point_on_both_curves_with_regular_equations_for_every_pairing() {
    let mut failed = Vec::new();
    let all = cells();
    for cell in &all {
        let name = format!("{:?} / {:?}", cell.first, cell.second);
        let mut g = build(cell, true);
        // The seed: the contact pulled 0.3 mm across and 0.4 mm off, the first curve moved.
        for (id, p) in &mut g.points {
            if *id == P {
                *p = [p[0] + 0.3, p[1] + 0.4];
            } else if *id == 2 {
                *p = [p[0] + 0.2, p[1] - 0.1];
            }
        }
        if let Err(e) = g.solve_in_place(None) {
            failed.push(format!("{name}: refused: {e}"));
            continue;
        }
        let (gap_a, dir_a) = measure(&g, 1);
        let (gap_b, dir_b) = measure(&g, 2);
        let off = turn(&g, dir_a, dir_b);
        let solved = g.inspect(None).unwrap();
        let expected = expected_freedom(cell);
        if gap_a > 1e-9 || gap_b > 1e-9 || off > 1e-9 || !solved.redundant.is_empty() || solved.freedom != expected {
            failed.push(format!(
                "{name}: gaps {gap_a:e} {gap_b:e} mm, turn {off:e}, redundant {:?}, freedom {} (expected {expected})",
                solved.redundant, solved.freedom
            ));
        }
    }
    assert!(all.len() >= 20, "{} cells", all.len());
    eprintln!("cells: {}", all.len());
    assert!(failed.is_empty(), "{} of {} cells fail:\n{}", failed.len(), all.len(), failed.join("\n"));
}
