use super::*;
use cad::Constraint::*;

// Both inputs share the same native constraint order, stopping tolerance and seed.
fn compare(mut s: cad::System) {
    let mut old = s.clone();
    let options = accuracy::options(&s);
    let fast = solve(&mut s, &options).unwrap();
    let reference = old.solve(&options);
    assert_eq!(
        (fast.converged, fast.dof, fast.determined, fast.redundant),
        (
            reference.converged,
            reference.dof,
            reference.determined,
            reference.redundant
        )
    );
    for (a, b) in s.x.iter().zip(&old.x) {
        assert!((a - b).abs() <= 1e-9, "{a} versus {b}");
    }
}

#[test]
fn fixed_and_floating_staircases_in_both_directions_match_the_native_step() {
    for fixed in [true, false] {
        for separate in [true, false] {
            for sign in [1., -1.] {
                let mut s = cad::System::new();
                let mut at = [30., -16.];
                let mut previous = s.point(at);
                if fixed {
                    s.constrain(Fix(previous, at));
                }
                for i in 0..24 {
                    let start = if i > 0 && separate {
                        let p = s.point(at);
                        s.constrain(Coincident(p, previous));
                        p
                    } else {
                        previous
                    };
                    let k = i % 2;
                    at[k] += 10. * sign;
                    previous = s.point(at);
                    let l = s.line(start, previous);
                    s.constrain(if k == 0 { Horizontal(l) } else { Vertical(l) });
                    if k == 0 {
                        s.constrain(Length(l, if i == 0 { 11. } else { 10. }));
                    }
                }
                compare(s);
            }
        }
    }
}

#[test]
fn a_part_given_and_a_temporary_hold_must_force_both_ends_before_an_edit_is_refused() {
    let mut s = cad::System::new();
    let a = s.point([0., 0.]);
    let b = s.point([10., 0.]);
    let c = s.point([10., 20.]);
    let horizontal = s.line(a, b);
    let vertical = s.line(b, c);
    s.constrain(Fix(a, [0., 0.])); // May also be supplied by the support part.
    s.constrain(Vertical(vertical));
    s.constrain(Length(horizontal, 11.));
    assert!(!impossible_hold(&s, &[c])); // b can still move vertically.
    s.constrain(Horizontal(horizontal));
    assert!(impossible_hold(&s, &[c]));
    assert!(!impossible_hold(&s, &[]));
    s.constraints.retain(|r| !matches!(r, Length(..)));
    s.constrain(Length(horizontal, 10. + 1e-8));
    assert!(!impossible_hold(&s, &[c]));
}

#[test]
fn inclined_lengths_and_redundant_rows_keep_the_general_solver() {
    let mut s = cad::System::new();
    let a = s.point([0., 0.]);
    let b = s.point([3., 4.]);
    let l = s.line(a, b);
    s.constrain(Length(l, 5.));
    let original = s.x.clone();
    assert!(solve(&mut s, &cad::Options::default()).is_none());
    s.constrain(Horizontal(l));
    assert!(solve(&mut s, &cad::Options::default()).is_none());
    assert_eq!(s.x, original);
    s.x[s.points[b.0] + 1] = 0.;
    s.constrain(Horizontal(l));
    assert!(solve(&mut s, &cad::Options::default()).is_none());
    assert!(!s.solve(&cad::Options::default()).redundant.is_empty());
}

#[test]
fn editing_at_a_converted_edge_keeps_both_of_its_given_endpoints() {
    use super::super::{comparison, solve_using, Holds, Purpose};
    use crate::{hold_external, Constraint as C, Curve, SketchGeometry};

    let mut g = SketchGeometry {
        origin: None,
        points: vec![
            (1, [0., 0.]),
            (2, [15., 0.]),
            (3, [15., 5.]),
            (4, [20., 4.]),
        ],
        curves: vec![
            (1, Curve::Line { a: 1, b: 2 }),
            (2, Curve::Line { a: 2, b: 3 }),
            (3, Curve::Line { a: 3, b: 4 }),
        ],
        constraints: vec![(1, C::Vertical(2)), (2, C::Length(2, 8.))],
    };
    hold_external(&mut g, &[1]);
    let solve = |fast| solve_using(&g, None, Purpose::Inspect, Holds::default(), fast);
    let solved = solve(true);
    comparison::compare(&solved, &solve(false));
    let s = solved.unwrap();
    assert_eq!(&s.points[..2], &g.points[..2]);
    assert_eq!(s.free_points, [4]);
    assert!((s.points[2].1[1] - 8.).abs() < 1e-6);
}

#[test]
fn a_long_dimension_off_origin_uses_the_same_rounded_length_derivative() {
    for start in [-28742102.312345, 14371234.8765432] {
        for travel in [1753811.123456789, -721128.987654321] {
            let mut s = cad::System::new();
            let a = s.point([start, -21.]);
            let b = s.point([start + travel, -21.]);
            let l = s.line(a, b);
            s.constrain(Horizontal(l));
            s.constrain(Length(l, travel.abs() * 1.876123));
            compare(s);
        }
    }
}
