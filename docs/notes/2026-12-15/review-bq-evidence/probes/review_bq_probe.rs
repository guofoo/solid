//! Review BQ probes (private archive only; never committed). Prints, asserts nothing.
use solid_engine::{plane_axes, Engine, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid, P2, P3};

fn sec(plane: Plane, h: f64, rot: P3, shift: P2, outline: Outline) -> ProfileSection {
    let (u, _, n) = plane_axes(plane);
    let _ = u;
    let (uu, vv, _) = plane_axes(plane);
    ProfileSection {
        frame: SketchFrame { plane, position: std::array::from_fn(|i| n[i] * h + uu[i] * shift[0] + vv[i] * shift[1]), rotation: rot },
        profile: Profile { outlines: vec![outline] },
    }
}
fn path(points: &[P2]) -> Outline {
    Outline::Path { start: points[0], segments: points[1..].iter().map(|&to| Segment::Line { to }).collect() }
}
fn rect(c: P2, s: P2) -> Outline { Outline::Rect { center: c, size: s } }
fn circle(c: P2, r: f64) -> Outline { Outline::Circle { center: c, radius: r } }
// world point of local p on an unrotated frame of plane at height h
fn world(plane: Plane, h: f64, p: P2) -> P3 {
    let (u, v, n) = plane_axes(plane);
    std::array::from_fn(|i| n[i] * h + u[i] * p[0] + v[i] * p[1])
}
fn report(name: &str, s: Vec<ProfileSection>, corners: &[P3]) {
    let r = MeshEngine::new().build(&Solid::Loft { sections: s });
    match r {
        Err(e) => println!("PROBE {name}: refused: {}", e.message),
        Ok(m) => {
            let worst = corners.iter().map(|c| {
                m.positions.iter().map(|p| (0..3).map(|i| (p[i] as f64 - c[i]).powi(2)).sum::<f64>().sqrt()).fold(f64::INFINITY, f64::min)
            }).fold(0., f64::max);
            let mut lo = [f64::INFINITY; 3]; let mut hi = [f64::NEG_INFINITY; 3];
            for p in &m.positions { for i in 0..3 { lo[i] = lo[i].min(p[i] as f64); hi[i] = hi[i].max(p[i] as f64); } }
            let f = |a: [f64;3]| format!("[{:.3},{:.3},{:.3}]", a[0], a[1], a[2]);
            println!("PROBE {name}: exact={} volume={:.6} reason={:?} bounds={}..{} corner_miss={:.6} faces={}",
                m.exact, m.volume, m.approximation_reason(), f(lo), f(hi), if corners.is_empty() { 0. } else { worst }, m.face_info.len());
        }
    }
}
fn rot(p: P2, deg: f64, c: P2) -> P2 {
    let (s, co) = deg.to_radians().sin_cos();
    let d = [p[0] - c[0], p[1] - c[1]];
    [c[0] + co * d[0] - s * d[1], c[1] + s * d[0] + co * d[1]]
}
fn mirror_x(p: P2) -> P2 { [-p[0], p[1]] }

#[test]
fn review_bq_probes() {
    let planes = [Plane::Xy, Plane::Xz, Plane::Yz];
    // 1. An oblique rectangle off the origin (sides along (4,3) and (-3,4), 20 by 10, centre (30,5)),
    //    to the same scaled 1.5 about its centre, 40 apart; and the oblique one first, an aligned frame-turned rect second.
    for p in planes {
        let c = [30., 5.];
        let corners_local = |k: f64| -> [P2; 4] {
            let a = [4. / 5., 3. / 5.]; let b = [-3. / 5., 4. / 5.];
            let hw = 10. * k; let hh = 5. * k;
            [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[x, y]| [c[0] + x * hw * a[0] + y * hh * b[0], c[1] + x * hw * a[1] + y * hh * b[1]])
        };
        let lo = corners_local(1.); let hi = corners_local(1.5);
        let mut expect: Vec<P3> = lo.iter().map(|&q| world(p, 0., q)).collect();
        expect.extend(hi.iter().map(|&q| world(p, 40., q)));
        // hand: similar rectangles 200 and 450 mm2, 40 apart: 40/3 (200 + 300 + 450) = 12666.667
        report(&format!("oblique-offcentre {p:?} (hand 12666.667)"), vec![sec(p, 0., [0.; 3], [0., 0.], path(&lo)), sec(p, 40., [0.; 3], [0., 0.], path(&hi))], &expect);
        // the same, second section below the first
        let mut expect2: Vec<P3> = lo.iter().map(|&q| world(p, 0., q)).collect();
        expect2.extend(hi.iter().map(|&q| world(p, -40., q)));
        report(&format!("oblique-offcentre-below {p:?} (hand 12666.667)"), vec![sec(p, 0., [0.; 3], [0., 0.], path(&lo)), sec(p, -40., [0.; 3], [0., 0.], path(&hi))], &expect2);
        // second drawn in the reverse direction from another corner
        let hr = [hi[2], hi[1], hi[0], hi[3]];
        report(&format!("oblique-offcentre-reversed-draw {p:?} (hand 12666.667)"), vec![sec(p, 0., [0.; 3], [0., 0.], path(&lo)), sec(p, 40., [0.; 3], [0., 0.], path(&hr))], &expect);
    }
    // 2. Outlines equal only by a mirror or a turn, on Xy, 40 apart.
    let l: Vec<P2> = vec![[0., 0.], [20., 0.], [20., 6.], [6., 6.], [6., 16.], [0., 16.]];
    let lm: Vec<P2> = l.iter().map(|&q| mirror_x(q)).map(|[x, y]| [x + 20., y]).collect(); // mirror about x=10
    let l_area = 20. * 6. + 6. * 10.; // 180
    println!("HAND L prism {:.3}", l_area * 40.);
    report("L to L (same) ", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], path(&l)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], path(&l))], &[]);
    report("L to mirror L", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], path(&l)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], path(&lm))], &[]);
    let lrev: Vec<P2> = { let mut v = l.clone(); v.rotate_left(3); v.reverse(); v };
    report("L to L (other start, reversed)", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], path(&l)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], path(&lrev))], &[]);
    // the mirror made by a flipped grid: same local coordinates on a grid turned over (normal reversed)
    report("L to L on flipped grid, same local (mirror in space)", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], path(&l)), sec(Plane::Xy, 40., [180., 0., 0.], [0., 0.], path(&l))], &[]);
    let lflip: Vec<P2> = l.iter().map(|&[x, y]| [x, -y]).collect();
    report("L to L on flipped grid, drawn flipped (same in space)", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], path(&l)), sec(Plane::Xy, 40., [180., 0., 0.], [0., 0.], path(&lflip))], &[]);
    // L turned 90 about its own point (3,3) into itself? no: a turn is a different outline
    let lt: Vec<P2> = l.iter().map(|&q| rot(q, 90., [10., 8.])).collect();
    report("L to L turned 90", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], path(&l)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], path(&lt))], &[]);
    // D and D turned a quarter about its centre
    let d = |t: f64| Outline::Path { start: rot([-5., -5.], t, [0., 0.]), segments: vec![
        Segment::Line { to: rot([0., -5.], t, [0., 0.]) },
        Segment::Arc { through: rot([5., 0.], t, [0., 0.]), to: rot([0., 5.], t, [0., 0.]) },
        Segment::Line { to: rot([-5., 5.], t, [0., 0.]) }] };
    println!("HAND D prism {:.3}", (50. + std::f64::consts::PI * 12.5) * 40.);
    report("D to D", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], d(0.)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], d(0.))], &[]);
    report("D to D turned 90", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], d(0.)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], d(90.))], &[]);
    report("D to D turned 180", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], d(0.)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], d(180.))], &[]);
    // D mirrored about y axis: arc on the other side
    let dm = Outline::Path { start: [5., -5.], segments: vec![
        Segment::Line { to: [0., -5.] }, Segment::Arc { through: [-5., 0.], to: [0., 5.] }, Segment::Line { to: [5., 5.] }] };
    report("D to mirror D", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], d(0.)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], dm)], &[]);
    // D on a frame turned 90 drawn turned back (same in space)
    report("D to D on grid turned 90 drawn back (same in space)", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], d(0.)), sec(Plane::Xy, 40., [0., 0., 90.], [0., 0.], d(-90.))], &[]);
    // slot: two arcs; centreline (-5,0)-(5,0), radius 3
    let slot = |t: f64| Outline::Path { start: rot([-5., -3.], t, [0., 0.]), segments: vec![
        Segment::Line { to: rot([5., -3.], t, [0., 0.]) },
        Segment::Arc { through: rot([8., 0.], t, [0., 0.]), to: rot([5., 3.], t, [0., 0.]) },
        Segment::Line { to: rot([-5., 3.], t, [0., 0.]) },
        Segment::Arc { through: rot([-8., 0.], t, [0., 0.]), to: rot([-5., -3.], t, [0., 0.]) }] };
    println!("HAND slot prism {:.3}", (60. + std::f64::consts::PI * 9.) * 40.);
    report("slot to slot", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], slot(0.)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], slot(0.))], &[]);
    report("slot to slot turned 30", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], slot(0.)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], slot(30.))], &[]);
    report("slot to slot turned 180 (same in space)", vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], slot(0.)), sec(Plane::Xy, 40., [0.; 3], [0., 0.], slot(180.))], &[]);
    // 3. Rectangles.
    let r2 = |a: Outline, b: Outline, name: &str, corners: &[P3]| report(name, vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], a), sec(Plane::Xy, 40., [0.; 3], [0., 0.], b)], corners);
    r2(rect([0., 0.], [20., 10.]), rect([0., 0.], [10., 20.]), "rect 20x10 to 10x20 same place (hand prismatoid 40/6(200+4*225+200)=8666.667)", &[]);
    r2(rect([0., 0.], [16., 8.]), rect([0., 0.], [15., 30.]), "rect 16x8 to 15x30 (quarter turned) (hand 40/6(128+4*15.5*19+450)=11706.667)", &[]);
    let sq = 15. / 2f64.sqrt();
    r2(rect([0., 0.], [16., 8.]), path(&[[0., -sq * 2.], [sq * 2., 0.], [0., sq * 2.], [-sq * 2., 0.]]), "rect to square turned 45", &[]);
    r2(rect([0., 0.], [16., 8.]), rect([20., 0.], [30., 15.]), "rect 16x8 to 30x15 centres 20 apart (hand 10906.667)",
        &[[-8., -4., 0.], [8., 4., 0.], [5., -7.5, 40.], [35., 7.5, 40.]]);
    r2(rect([0., 0.], [30., 6.]), rect([0., 0.], [6., 30.]), "rect 30x6 to 6x30 crossing (hand 40/6(180+4*324+180)=11040)", &[]);
    r2(rect([0., 0.], [10., 10.]), rect([0., 0.], [30., 6.]), "square 10 to rect 30x6 (hand 40/6(100+4*160+180)=6133.333)", &[]);
    r2(rect([0., 0.], [30., 30.]), rect([0., 0.], [10., 10.]), "square 30 to square 10 inside (hand 40/3(900+300+100)=17333.333)", &[]);
    // 4. Circles.
    let c2 = |a: Outline, b: Outline, h: f64, rotb: P3, name: &str| report(name, vec![sec(Plane::Xy, 0., [0.; 3], [0., 0.], a), sec(Plane::Xy, h, rotb, [0., 0.], b)], &[]);
    c2(circle([0., 0.], 8.), circle([20., 0.], 15.), 40., [0.; 3], "circle 8 to 15 centres 20 apart in x (hand 17132.152, bounds x -8..35 y -15..15)");
    c2(circle([0., 0.], 15.), circle([0., 0.], 8.), 40., [0.; 3], "circle 15 below 8 above (hand 17132.152)");
    c2(circle([0., 0.], 8.), circle([0., 0.], 8.), 40., [0.; 3], "equal circles (hand 8042.477)");
    c2(circle([0., 0.], 8.), circle([10., 0.], 8.), 40., [0.; 3], "equal circles 10 apart (hand 8042.477, bounds x -8..18)");
    c2(circle([0., 0.], 8.), circle([20., 5.], 15.), 40., [180., 0., 0.], "circle to flipped grid circle at local (20,5) (hand 17132.152, bounds x -8..35 y -20..10)");
    c2(circle([0., 0.], 8.), circle([20., 5.], 15.), -40., [0.; 3], "circle to circle below at (20,5) (hand 17132.152, bounds x -8..35 y -15..20 z -40..0)");
    for p in planes {
        let a = sec(p, 0., [0.; 3], [0., 0.], circle([0., 0.], 8.));
        // second on a grid turned 37 about the normal, shifted 27 along u, centre drawn so it is at world local (20,5)
        let (_, _, n) = plane_axes(p);
        let want = rot([20. - 27., 5.], -37., [0., 0.]);
        let b = sec(p, 40., n.map(|x| x * 37.), [27., 0.], circle(want, 15.));
        let e0 = world(p, 0., [0., 0.]); let e1 = world(p, 40., [20., 5.]);
        println!("HAND {p:?}: bottom centre {e0:?} r8, top centre {e1:?} r15, 17132.152");
        report(&format!("circle to circle on grid turned 37 shifted 27 {p:?}"), vec![a, b], &[]);
    }
}
