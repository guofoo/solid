//! Reviewer Z's sketch cases (private copy only). Same file on the branch and on main.
use solid_engine::{Constraint::*, Constraint, Curve, SketchGeometry, P2};

const HELD: u32 = u32::MAX - 3; // as hold_external numbers its Fix rows

fn g(points: Vec<(u32, P2)>, curves: Vec<(u32, Curve)>, constraints: Vec<(u32, Constraint)>, origin: Option<u32>) -> SketchGeometry {
    #[allow(unused_mut)]
    let mut s = SketchGeometry { points, curves, constraints, ..Default::default() };
    let _ = origin;
    //ORIGIN s.origin = origin;
    s
}
fn line(a: u32, b: u32) -> Curve { Curve::Line { a, b } }
fn bits(v: f64) -> String { format!("{v:?}") }
fn show(tag: &str, s: &SketchGeometry) {
    let i = s.inspect(None);
    let lists = match &i {
        Ok(v) => format!("OK {:?} freedom {} free {:?} radii {:?} redundant {:?}", v.state, v.freedom, v.free_points, v.free_radii, v.redundant),
        Err(e) => format!("ERR failing {:?} '{}'", e.failing, e.message),
    };
    let mut stored = s.clone();
    let r = stored.solve_stored();
    let pose = |g: &SketchGeometry| g.points.iter().map(|(id, p)| format!("{id}:({},{})", bits(p[0]), bits(p[1]))).collect::<Vec<_>>().join(" ")
        + " | " + &g.curves.iter().filter_map(|(id, c)| match c { Curve::Circle { radius, .. } => Some(format!("c{id}:{}", bits(*radius))), _ => None }).collect::<Vec<_>>().join(" ");
    println!("CASE {tag}\n  inspect: {lists}\n  stored-solve: {}\n  before: {}\n  after:  {}",
        match &r { Ok(()) => "ok".to_string(), Err(e) => format!("ERR failing {:?} '{}'", e.failing, e.message) }, pose(s), pose(&stored));
    // an edit: the last relation added as the new one
    let last = s.constraints.iter().map(|c| c.0).filter(|&id| id < HELD).max().unwrap_or(0);
    let mut edit = s.clone();
    let e = edit.solve_edit(None, u64::from(last));
    println!("  edit(last new={last}): {}\n  edited: {}", match &e { Ok(()) => "ok".into(), Err(e) => format!("ERR failing {:?} '{}'", e.failing, e.message) }, pose(&edit));
    let c = s.check_added_constraints(&[last]);
    println!("  check_added([{last}]): {}", match &c { Ok(()) => "ok".into(), Err(e) => format!("ERR failing {:?} '{}'", e.failing, e.message) });
}

#[test]
fn rz_cases() {
    let o = (0, [0., 0.]);
    let fo = (100, Fix(0));
    // 3a: the same Coincident twice
    show("3a coincident twice", &g(vec![o, (1, [0., 0.]), (2, [10., 3.])], vec![(1, line(1, 2))],
        vec![fo, (1, Coincident(0, 1)), (2, Coincident(0, 1))], Some(0)));
    // 3b: a ring of three
    show("3b ring of three", &g(vec![o, (1, [10., 0.]), (2, [10., 0.]), (3, [10., 0.]), (4, [20., 5.]), (5, [0., 9.])],
        vec![(1, line(1, 4)), (2, line(2, 5)), (3, line(3, 0))],
        vec![fo, (1, Coincident(1, 2)), (2, Coincident(2, 3)), (3, Coincident(3, 1))], Some(0)));
    // 3b': ring of three, one slightly off (1e-9) in the stored pose
    show("3b' ring of three stored 1e-9 apart", &g(vec![o, (1, [10., 0.]), (2, [10. + 1e-9, 0.]), (3, [10., 1e-9]), (4, [20., 5.]), (5, [0., 9.])],
        vec![(1, line(1, 4)), (2, line(2, 5)), (3, line(3, 0))],
        vec![fo, (1, Coincident(1, 2)), (2, Coincident(2, 3)), (3, Coincident(3, 1))], Some(0)));
    // 3c: Coincident between two fixed points 0.5 apart
    show("3c two fixed 0.5 apart", &g(vec![o, (1, [0.5, 0.]), (2, [5., 5.])], vec![(1, line(1, 2))],
        vec![fo, (1, Fix(1)), (2, Coincident(0, 1))], Some(0)));
    // 3d: Coincident implied by two dimensions (TranslationX 0 and TranslationY 0)
    show("3d implied by two dimensions", &g(vec![o, (1, [0., 0.]), (2, [7., 4.])], vec![(1, line(1, 2))],
        vec![fo, (1, TranslationX(0, 1, 0.)), (2, TranslationY(0, 1, 0.)), (3, Coincident(0, 1))], Some(0)));
    // 3d': the dimensions after the Coincident
    show("3d' coincident then two dimensions", &g(vec![o, (1, [0., 0.]), (2, [7., 4.])], vec![(1, line(1, 2))],
        vec![fo, (1, Coincident(0, 1)), (2, TranslationX(0, 1, 0.)), (3, TranslationY(0, 1, 0.))], Some(0)));
    // 3e: a point coincident with a fixed point and dimensioned 5 mm from it
    show("3e coincident and 5 mm", &g(vec![o, (1, [0., 0.]), (2, [7., 4.])], vec![(1, line(1, 2))],
        vec![fo, (1, Coincident(0, 1)), (2, Distance(0, 1, 5.))], Some(0)));
    // 3f: Equal between two circles with different typed diameters
    show("3f equal, diameters 10 and 12", &g(vec![o, (1, [20., 0.])], vec![(1, Curve::Circle { center: 0, radius: 5. }), (2, Curve::Circle { center: 1, radius: 6. })],
        vec![fo, (1, Diameter(1, 10.)), (2, Diameter(2, 12.)), (3, Equal(1, 2))], Some(0)));
    // 3f': equal, one typed, stored 1e-8 off
    show("3f' equal, one typed 70, stored off", &g(vec![o, (1, [80., 0.])], vec![(1, Curve::Circle { center: 0, radius: 34.9999999899999 }), (2, Curve::Circle { center: 1, radius: 35.00000001 })],
        vec![fo, (1, Diameter(1, 70.)), (2, Equal(1, 2))], Some(0)));
    // 3g: a typed diameter of 0
    show("3g diameter 0", &g(vec![o, (1, [20., 0.])], vec![(1, Curve::Circle { center: 1, radius: 3. })],
        vec![fo, (1, Diameter(1, 0.))], Some(0)));
    // 4: two fixed things at one place
    for (tag, d) in [("9e-7", 9e-7), ("1.1e-6", 1.1e-6), ("1e-10", 1e-10)] {
        show(&format!("4a origin and a reference {tag} apart"), &g(vec![o, (5, [d, 0.]), (6, [0., 0.]), (7, [30., 10.])], vec![(1, line(6, 7))],
            vec![fo, (1, Coincident(6, 0)), (2, Coincident(6, 5)), (HELD, Fix(5))], Some(0)));
        show(&format!("4b a Fix and a reference {tag} apart"), &g(vec![o, (4, [10., 10.]), (5, [10. + d, 10.]), (6, [10., 10.]), (7, [30., 10.])], vec![(1, line(6, 7))],
            vec![fo, (3, Fix(4)), (1, Coincident(6, 4)), (2, Coincident(6, 5)), (HELD, Fix(5))], Some(0)));
        show(&format!("4c two references {tag} apart"), &g(vec![o, (4, [10., 10.]), (5, [10. + d, 10.]), (6, [10., 10.]), (7, [30., 10.])], vec![(1, line(6, 7))],
            vec![fo, (1, Coincident(6, 5)), (2, Coincident(6, 4)), (HELD, Fix(5)), (HELD - 1, Fix(4))], Some(0)));
    }
    // 5: under-defined: free points and a free circle, with unrounded numbers
    show("5a free points and circle", &g(vec![o, (1, [1.2345678901234567, 9.87654321]), (2, [33.333333333333336, -2.718281828459045]), (3, [-7.1, 3.3])],
        vec![(1, line(1, 2)), (2, Curve::Circle { center: 3, radius: 4.442882938158366 })],
        vec![fo, (1, Horizontal(1))], Some(0)));
    // 5a': a free line with a coincident end on the origin and a tangent circle
    show("5a' free tangent", &g(vec![o, (2, [33.333333333333336, -2.718281828459045]), (3, [10., 10.])],
        vec![(1, line(0, 2)), (2, Curve::Circle { center: 3, radius: 5. })],
        vec![fo, (1, Tangent(1, 2))], Some(0)));
    // 5b: a line from a fixed point just outside a circle, tangent to it: two branches 2e-3 apart
    {
        let r: f64 = 5.; let dd: f64 = 5.0000004; // the point at distance dd from the centre
        let t = (dd * dd - r * r).sqrt(); // tangent length
        let ang = (r / dd).asin();
        for sign in [1., -1.] {
            let dir = [ (-ang * sign).cos(), (-ang * sign).sin() ]; // from the point towards the tangent point, roughly -x
            let p = [dd, 0.];
            let q = [p[0] - t * 1.0 * (ang * sign).cos() * 1.0, p[1] - t * (ang * sign).sin()];
            let _ = dir;
            show(&format!("5b tangent from a near point, branch {sign}"), &g(vec![o, (1, p), (2, [q[0] + 1e-9, q[1] - 1e-9])],
                vec![(1, line(1, 2)), (2, Curve::Circle { center: 0, radius: r })],
                vec![fo, (1, Fix(1)), (2, Radius(2, r)), (3, Tangent(1, 2)), (4, Length(1, t))], Some(0)));
        }
    }
    // 5c: an arc nearly a half turn: ends fixed 10 apart, radius typed 5.0000001; centre on either side
    for sign in [1., -1.] {
        let r: f64 = 5.0000001; let h = (r * r - 25.).sqrt();
        show(&format!("5c arc nearly a half turn, centre side {sign}"), &g(vec![o, (1, [-5., 0.]), (2, [5., 0.]), (3, [1e-9, sign * h + 1e-9])],
            vec![(1, Curve::Arc { center: 3, start: 2, end: 1, clockwise: false })],
            vec![fo, (1, Fix(1)), (2, Fix(2)), (3, Radius(1, r))], Some(0)));
    }
}
