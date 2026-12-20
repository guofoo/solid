//! kernel2 (decision N-109): a fillet along an open chain whose end vertex has the adjoining face's
//! two boundary edges tangent to each other. The designer's lever: a web whose outline is two
//! circles joined by their outer tangents, extruded 8; a round boss on the large end of the same
//! radius as that end, standing `step` above and below the web (one cylinder with the web's end
//! wall); their union; a fillet at the foot of the boss. The junction is an arc on the web's face
//! that ends, at each side, where the web's straight side leaves the cylinder tangent to it: the
//! web's face narrows to nothing between the arc and the side edge, and the fillet's end is cut off
//! by the side face, whose plane is tangent to the boss there.
//!
//! Before the repair, the fillet failed ("cannot close a corner", Corner Edge Computation Failure)
//! in two ways. Where the boss's axis lies a hair (4e-11 mm, as a sketch solver leaves it) from the
//! end's centre, the side edge at the junction's end (side face | boss) has its faces tangent
//! there, and the radial-sector test of its convexity read the sign of a dot product that is zero
//! but for rounding (`blend::fillet_corner::topology`, `make_nx1_corner_topology`): for some sizes
//! neither rail was extended and the rail on the boss never reached the side edge. And from a boss
//! radius of about 17.5 here, the intersection of the fillet with the side face's plane, which
//! touches the fillet where it meets the boss, came back as one curve running on through that point
//! and back down to the web, and its far end was taken as the corner's vertex
//! (`blend::fillet_geom::p4`, `calc_rail_int_extended_edgeuse`).
//!
//! Generated from lists: the large end's (and the boss's) radius, the small end's radius, the
//! distance between the centres, the step and the fillet's radius, the boss's axis on the end's
//! centre or a hair off it, the junction on top or underneath, and one half of it picked or both.
//! Every cell is a body that builds to the volume worked here independently, or a refusal in the
//! words the list expects.
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep::topology::brep::validation::{check_brep, CheckLevel};
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guard, new_kernel, query, stack_size, BrepError, CancelToken};
use makepad_csg_cad::{Seg, Shape, Sketch};
use std::f64::consts::PI;

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    let worker = std::thread::Builder::new().stack_size(stack_size());
    worker.spawn(move || guard::guarded(stack_size(), &CancelToken::new(), None, f).unwrap()).unwrap().join().unwrap();
}

/// The web's thickness.
const WEB: f64 = 8.;

/// The lists of the table.
const LARGE: [f64; 8] = [12., 15., 16.5, 17.09, 17.125, 18., 20., 30.];
/// The small end's radius; `None`: equal to the large end's (parallel sides).
const SMALL: [Option<f64>; 3] = [Some(5.), Some(10.), None];
const DISTANCE: [f64; 3] = [60., 100., 200.];
/// The step the boss stands above the web, and the fillet radii for it (1, 2, 3 and the step).
const STEPS: [(f64, &[f64]); 2] = [(3., &[1., 2., 3.]), (4., &[1., 2., 3., 4.])];
/// Where the boss's axis lies from the large end's centre, along the web and across it: on it,
/// or 4e-11 mm towards the small end, as a sketch solver leaves a circle drawn on the end's
/// edge (the designer's document: 8e-11 mm). The web's sides then cut into the boss by 4e-11
/// times the sine of their slope.
const OFFSET: [[f64; 2]; 2] = [[0., 0.], [4e-11, 0.]];

#[derive(Clone, Copy, Debug)]
struct Cell {
    large: f64,
    small: f64,
    distance: f64,
    step: f64,
    radius: f64,
    /// The boss's axis from the large end's centre, along the web and across it.
    offset: [f64; 2],
    /// The junction at the web's top face (+z) or under it.
    top: bool,
    /// Both halves of the junction picked, or the half at +y.
    both: bool,
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "boss {} small {} distance {} step {} R{} off ({:e}, {:e}) {} {}", self.large, self.small, self.distance, self.step, self.radius, self.offset[0], self.offset[1],
            if self.top { "top" } else { "underneath" }, if self.both { "both halves" } else { "one half" })
    }
}

fn cells() -> Vec<Cell> {
    let mut out = Vec::new();
    for large in LARGE {
        for small in SMALL {
            for distance in DISTANCE {
                for (step, radii) in STEPS {
                    for &radius in radii {
                        for offset in OFFSET {
                            for top in [true, false] {
                                for both in [true, false] {
                                    out.push(Cell { large, small: small.unwrap_or(large), distance, step, radius, offset, top, both });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// The web: the two circles (large at the origin, small at `d` along x) joined by their outer
/// tangents, from z = -WEB/2 to WEB/2.
fn web(k: &mut Kernel, r1: f64, r2: f64, d: f64) -> Result<Body, BrepError> {
    let a = ((r1 - r2) / d).asin();
    let (s, c) = (a.sin(), a.cos());
    let outline = Sketch::new(vec![Shape::Path {
        start: [r1 * s, -r1 * c],
        segs: vec![
            Seg::Line([d + r2 * s, -r2 * c]),
            Seg::ArcThrough { through: [d + r2, 0.], to: [d + r2 * s, r2 * c] },
            Seg::Line([r1 * s, r1 * c]),
            Seg::ArcThrough { through: [-r1, 0.], to: [r1 * s, -r1 * c] },
        ],
    }]);
    ops::extrude(k, &outline, &Frame { origin: [0., 0., -WEB / 2.], u: [1., 0., 0.], v: [0., 1., 0.] }, [0., 0., 1.], WEB)
}

/// The union of the web and the boss (radius `r1` at `offset` from the origin, `step` above and
/// below).
fn lever(k: &mut Kernel, c: &Cell) -> Result<Body, BrepError> {
    let web = web(k, c.large, c.small, c.distance)?;
    let circle = Sketch::new(vec![Shape::Circle { center: c.offset, r: c.large }]);
    let frame = Frame { origin: [0., 0., -WEB / 2. - c.step], u: [1., 0., 0.], v: [0., 1., 0.] };
    let boss = ops::extrude(k, &circle, &frame, [0., 0., 1.], WEB + 2. * c.step)?;
    ops::boolean(k, BoolMode::Union, web, boss)
}

/// The area of the web's outline: the tangent band and the two circles' outer arcs.
fn outline_area(r1: f64, r2: f64, d: f64) -> f64 {
    let a = ((r1 - r2) / d).asin();
    (d * d - (r1 - r2) * (r1 - r2)).sqrt() * (r1 + r2) + r1 * r1 * (PI / 2. + a) + r2 * r2 * (PI / 2. - a)
}

/// The fill a concave fillet of radius `rr` adds at the foot of the boss (radius `b`) on the
/// whole junction: at a distance u from the wall the fillet stands h(u) = R - √(R² - (R - u)²)
/// over the web's face, which at a radius ρ = b + u from the boss's axis spans the angle
/// 2 (π/2 - a - acos(b / ρ)) between the two side lines (each at distance b from the axis,
/// a the tangents' slope). The fill is ∫₀^R h(u) ρ Θ(ρ) du, by Simpson's rule in s = √u (which
/// takes away the √u at the wall), to better than 1e-8 mm³.
fn fill(b: f64, r2: f64, d: f64, rr: f64) -> f64 {
    let a = ((b - r2) / d).asin();
    let f = |s: f64| {
        let u = s * s;
        let h = rr - s * (2. * rr - u).max(0.).sqrt();
        let theta = 2. * (PI / 2. - a - (b / (b + u)).acos());
        h * (b + u) * theta * 2. * s
    };
    let n = 4000;
    let top = rr.sqrt();
    let step = top / n as f64;
    let mut sum = f(0.) + f(top);
    for i in 1..n {
        sum += if i % 2 == 1 { 4. } else { 2. } * f(i as f64 * step);
    }
    sum * step / 3.
}

/// What a cell builds to: the body's volume by hand, and the junction's edges to pick.
fn expected_volume(c: &Cell) -> f64 {
    let union = outline_area(c.large, c.small, c.distance) * WEB + PI * c.large * c.large * 2. * c.step;
    let whole = fill(c.large, c.small, c.distance, c.radius);
    union + if c.both { whole } else { whole / 2. }
}

/// The refusals the list expects, by cell. One half of the junction picked: the fillet would
/// end at the junction's middle, where the picked edge runs on smoothly into the other half
/// (the kernel ends a fillet only where a face or an edge stops it; the engine picks the whole
/// tangent chain). Every other cell builds.
fn expected_refusal(c: &Cell) -> Option<&'static str> {
    (!c.both).then_some("where the selected edge runs on smoothly into an edge that is not selected")
}

/// The cells that build to their figure, every new face a fillet's, where the kernel's check
/// finds a curve's B-spline form off its shape: a circle's 1.6e-7 or 2.2e-7 mm off its arc
/// (`SmEllipse` tests 1 and 2, which allow 1.5e-9; the rail on the boss, its arc starting
/// 2.4e-6 degrees short of a quarter turn at the tangent point of parallel sides), or a
/// B-spline with coincident control points, a point of zero speed and a cusp (`SmBSplineCurve`
/// tests 5, 11, 13, 14 and 15; also with the opposite-rail repair taken out). A known problem
/// (kernel2), in the kernel's curves: large, small, distance, step, radius, offset along the
/// web, top.
const CHECK_FINDINGS: &[(f64, f64, f64, f64, f64, f64, bool)] = &[
    (20., 20., 100., 3., 3., 0., false),
    (30., 30., 200., 4., 4., 0., true),
    (17.09, 5., 60., 3., 3., 4e-11, false),
    (17.09, 5., 60., 4., 3., 4e-11, false),
    (20., 20., 100., 3., 3., 4e-11, true),
    (20., 20., 200., 3., 3., 4e-11, true),
];

/// The lines of the kernel's check a cell of [`CHECK_FINDINGS`] may give.
const CURVE_FINDINGS: [&str; 7] = [
    "SmEllipse::Test #1 ",
    "SmEllipse::Test #2 ",
    "SmBSplineCurve::Test #5 ",
    "SmBSplineCurve::Test #11 ",
    "SmBSplineCurve::Test #13 ",
    "SmBSplineCurve::Test #14 ",
    "SmBSplineCurve::Test #15 ",
];

/// The kernel's tolerance (`geom::tol::ZONE_TOL_3D`): each fillet face lies within it of the
/// rolling ball's surface, so the body's volume may differ from the hand figure by the fillet
/// faces' area times it (the web, the boss and their planes are exact).
const TOLERANCE: f64 = 1e-5;

/// One cell: None when it is as the list says, else what is wrong.
fn check(c: &Cell) -> Result<Option<String>, BrepError> {
    let mut k = new_kernel();
    let mut b = lever(&mut k, c)?;
    let z = if c.top { WEB / 2. } else { -WEB / 2. };
    let picks: Vec<_> = query::edges(&k, &mut b)?
        .into_iter()
        .filter(|e| (e.mid[2] - z).abs() < 1e-7 && ((e.mid[0] * e.mid[0] + e.mid[1] * e.mid[1]).sqrt() - c.large).abs() < 1e-6 && e.mid[0] > 0.)
        .filter(|e| c.both || e.mid[1] > 0.)
        .map(|e| e.id)
        .collect();
    if picks.len() != if c.both { 2 } else { 1 } {
        return Ok(Some(format!("{c}: {} edges of the junction found", picks.len())));
    }
    let made = ops::fillet(&mut k, &mut b, &picks, c.radius);
    match (made, expected_refusal(c)) {
        (Err(e), Some(words)) => {
            let said = format!("{e}");
            Ok((!said.contains(words)).then(|| format!("{c}: refused \"{said}\", where the list expects \"{words}\"")))
        }
        (Err(e), None) => Ok(Some(format!("{c}: refused: {e}"))),
        (Ok(()), Some(words)) => Ok(Some(format!("{c}: built, where the list expects the refusal \"{words}\""))),
        (Ok(()), None) => {
            let volume = query::volume_area(&k, &mut b, 1e-11)?.0;
            let faces = query::faces(&k, &mut b)?;
            let rounds: Vec<_> = faces.iter().filter(|f| !matches!(f.kind, "plane" | "cone" | "extrusion")).collect();
            let round_area: f64 = rounds.iter().map(|f| f.area).sum();
            let truth = expected_volume(c);
            let allowed = TOLERANCE * round_area + 1e-6;
            let mut wrong = Vec::new();
            if (volume - truth).abs() > allowed {
                wrong.push(format!("volume {volume:.6} for {truth:.6} (off {:+.2e}, allowed {allowed:.1e})", volume - truth));
            }
            if rounds.len() != picks.len() || rounds.iter().any(|f| f.kind != "revolution") {
                wrong.push(format!("new faces {:?}, where one surface of revolution per edge picked", rounds.iter().map(|f| f.kind).collect::<Vec<_>>()));
            }
            let listed = c.offset[1] == 0. && CHECK_FINDINGS.contains(&(c.large, c.small, c.distance, c.step, c.radius, c.offset[0], c.top));
            match check_brep(&mut k, &mut b, CheckLevel::Level1) {
                Ok(r) if r.is_valid() && listed => wrong.push("valid by the kernel's check, where the list expects a curve's finding".into()),
                Ok(r) if r.is_valid() => {}
                Ok(r) if listed && r.lines().iter().all(|l| CURVE_FINDINGS.iter().any(|f| l.starts_with(f))) => {}
                Ok(r) => wrong.push(format!("the kernel's check: {:?}", r.lines())),
                Err(e) => wrong.push(format!("the kernel's check failed: {e:?}")),
            }
            Ok((!wrong.is_empty()).then(|| format!("{c}: {}", wrong.join("; "))))
        }
    }
}

/// The cells of `table` that are not as the list says, run on four threads, each taking the
/// next cell not yet taken.
fn wrong_cells(table: Vec<Cell>) -> Vec<String> {
    let table = std::sync::Arc::new(table);
    let next = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (send, receive) = std::sync::mpsc::channel();
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let (table, next, send) = (table.clone(), next.clone(), send.clone());
            std::thread::Builder::new()
                .stack_size(stack_size())
                .spawn(move || {
                    while let Some(c) = table.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).copied() {
                        eprintln!("BEGIN\t{c}");let r = guard::guarded(stack_size(), &CancelToken::new(), None, || check(&c));
                        eprintln!("END\t{c}");let _ = send.send(match r {
                            Ok(None) => None,
                            Ok(Some(wrong)) => Some(wrong),
                            Err(e) => Some(format!("{c}: the case could not be built: {e}")),
                        });
                    }
                })
                .unwrap()
        })
        .collect();
    drop(send);
    let wrong: Vec<String> = receive.into_iter().flatten().collect();
    for w in workers {
        w.join().unwrap();
    }
    wrong
}

#[test]
fn a_fillet_ending_where_the_face_beside_it_narrows_to_nothing_builds() {
    let full=cells();
    assert_eq!(full.len(),4032);
    let group:usize=std::env::var("CQ_GROUP").unwrap().parse().unwrap();
    let table=full[group*1008..(group+1)*1008].to_vec();
    let n = table.len();
    let wrong = wrong_cells(table);
    assert!(wrong.is_empty(), "{} of {n} cells are not as the list says:\n{}", wrong.len(), wrong.join("\n"));
}

/// The boss's axis a few hundredths of a nanometre further off, both halves picked: 1e-10 mm
/// towards the small end or away from it, or 6e-11 across the web. Where the web's side then
/// cuts into the boss or stands off it by 4e-11 mm or more, some cells are refused ("Corner Edge
/// Computation Failure": the side's plane meets the boss along two lines a few hundredths of a
/// micrometre apart, or misses it, and the corner's edge down the side is not found; boss 30 on
/// ends 5 and 10, 60 apart, 1e-10 towards the small end), or build with a cusp in a curve. A
/// known problem (kernel2): not repaired.
const HAIR: [[f64; 2]; 3] = [[1e-10, 0.], [-1e-10, 0.], [0., 6e-11]];

#[test]
#[ignore = "known problem (kernel2): a boss 4e-11 mm or more proud of the web's side, or off it"]
fn a_fillet_ending_where_the_side_is_a_hair_off_the_boss_builds() {
    let table: Vec<Cell> = cells()
        .into_iter()
        .filter(|c| c.both && c.offset == [0., 0.])
        .flat_map(|c| HAIR.map(|offset| Cell { offset, ..c }))
        .collect();
    let n = table.len();
    let wrong = wrong_cells(table);
    assert!(wrong.is_empty(), "{} of {n} cells are not as the list says:\n{}", wrong.len(), wrong.join("\n"));
}

/// ∫₀^R h(u) w(u) du for the fillet's height h(u) = R - √(R² - (R - u)²) at a distance u from
/// the wall, by Simpson's rule in s = √u.
fn under_fillet(rr: f64, w: impl Fn(f64) -> f64) -> f64 {
    let f = |s: f64| {
        let u = s * s;
        (rr - s * (2. * rr - u).max(0.).sqrt()) * w(u) * 2. * s
    };
    let n = 4000;
    let top = rr.sqrt();
    let step = top / n as f64;
    let mut sum = f(0.) + f(top);
    for i in 1..n {
        sum += if i % 2 == 1 { 4. } else { 2. } * f(i as f64 * step);
    }
    sum * step / 3.
}

fn prism(k: &mut Kernel, shape: Shape, z0: f64, height: f64) -> Result<Body, BrepError> {
    ops::extrude(k, &Sketch::new(vec![shape]), &Frame { origin: [0., 0., z0], u: [1., 0., 0.], v: [0., 1., 0.] }, [0., 0., 1.], height)
}

/// What a side cell is to come to: a body of this volume by hand, or a refusal in these words.
enum Expect {
    Volume(f64),
    Refused(&'static str),
}

/// The side cells: what each builds, the edges at the boss's foot to pick, the fillet's radius
/// and what it is to come to.
fn side_case(k: &mut Kernel, name: &str) -> Result<(Body, Vec<makepad_csg_brep::EdgeId>, f64, Expect), BrepError> {
    let (t, step, rr) = (WEB, 4., 3.);
    let top = t / 2.;
    match name {
        "a round boss flush with a straight side of a plate" => {
            // the plate x 0..80, y -30..30; the boss of radius 15 at (15, 0) touches its side x = 0
            let (w, h, b) = (80., 60., 15.);
            let plate = prism(k, Shape::Rect { center: [w / 2., 0.], size: [w, h], corner: 0., chamfer: 0. }, -top, t)?;
            let boss = prism(k, Shape::Circle { center: [b, 0.], r: b }, -top, t + step)?;
            let mut body = ops::boolean(k, BoolMode::Union, plate, boss)?;
            let picks = query::edges(k, &mut body)?.into_iter()
                .filter(|e| (e.mid[2] - top).abs() < 1e-7 && (((e.mid[0] - b).powi(2) + e.mid[1].powi(2)).sqrt() - b).abs() < 1e-6)
                .map(|e| e.id).collect();
            // The boss's foot is a circle touching the plate's side at one point, where its two
            // halves meet: the fillet would run off the plate there. Refused, and the words say
            // where.
            Ok((body, picks, rr, Expect::Refused("cannot close the corner at (0.000, 0.000, 4.000), where 2 of the selected edges meet")))
        }
        "a square boss flush with two sides of a plate" => {
            // the plate x 0..80, y 0..60; the boss 20 x 20 in its corner at the origin
            let (w, h, s) = (80., 60., 20.);
            let plate = prism(k, Shape::Rect { center: [w / 2., h / 2.], size: [w, h], corner: 0., chamfer: 0. }, -top, t)?;
            let boss = prism(k, Shape::Rect { center: [s / 2., s / 2.], size: [s, s], corner: 0., chamfer: 0. }, -top, t + step)?;
            let mut body = ops::boolean(k, BoolMode::Union, plate, boss)?;
            let picks = query::edges(k, &mut body)?.into_iter()
                .filter(|e| (e.mid[2] - top).abs() < 1e-7 && ((e.mid[0] - s).abs() < 1e-7 && e.mid[1] < s || (e.mid[1] - s).abs() < 1e-7 && e.mid[0] < s))
                .map(|e| e.id).collect();
            // two straight runs of the quarter-round's section, and a quarter turn round the
            // boss's inner corner
            let fill = 2. * s * rr * rr * (1. - PI / 4.) + under_fillet(rr, |u| u * PI / 2.);
            Ok((body, picks, rr, Expect::Volume(w * h * t + s * s * step + fill)))
        }
        _ => {
            // the lever, boss 18, a 4 mm fillet on a 3 mm step
            let c = Cell { large: 18., small: 10., distance: 100., step: 3., radius: 4., offset: [0., 0.], top: true, both: true };
            let mut body = lever(k, &c)?;
            let picks = query::edges(k, &mut body)?.into_iter()
                .filter(|e| (e.mid[2] - top).abs() < 1e-7 && ((e.mid[0] * e.mid[0] + e.mid[1] * e.mid[1]).sqrt() - c.large).abs() < 1e-6 && e.mid[0] > 0.)
                .map(|e| e.id).collect();
            Ok((body, picks, c.radius, Expect::Refused("the 4 mm fillet does not fit: a face beside the selected edges is 3 mm wide, narrower than that")))
        }
    }
}

const SIDE: [&str; 3] = [
    "a round boss flush with a straight side of a plate",
    "a square boss flush with two sides of a plate",
    "the lever with the fillet's radius larger than the step",
];

#[test]
fn one_step_to_the_side() {
    run(|| {
        let mut wrong = Vec::new();
        for name in SIDE {
            let mut k = new_kernel();
            let (mut b, picks, rr, expect) = side_case(&mut k, name)?;
            match (ops::fillet(&mut k, &mut b, &picks, rr), expect) {
                (Ok(()), Expect::Volume(truth)) => {
                    let volume = query::volume_area(&k, &mut b, 1e-11)?.0;
                    let faces = query::faces(&k, &mut b)?;
                    let rounds: Vec<_> = faces.iter().filter(|f| !matches!(f.kind, "plane" | "cone" | "extrusion")).collect();
                    let allowed = TOLERANCE * rounds.iter().map(|f| f.area).sum::<f64>() + 1e-6;
                    if (volume - truth).abs() > allowed {
                        wrong.push(format!("{name}: {volume:.6} for {truth:.6} (allowed {allowed:.1e})"));
                    }
                    if rounds.is_empty() || rounds.iter().any(|f| f.kind != "revolution") {
                        wrong.push(format!("{name}: new faces {:?}", rounds.iter().map(|f| f.kind).collect::<Vec<_>>()));
                    }
                    match check_brep(&mut k, &mut b, CheckLevel::Level1) {
                        Ok(r) if r.is_valid() => {}
                        Ok(r) => wrong.push(format!("{name}: the kernel's check: {:?}", r.lines())),
                        Err(e) => wrong.push(format!("{name}: the kernel's check failed: {e:?}")),
                    }
                }
                (Err(e), Expect::Refused(words)) if format!("{e}").contains(words) => {}
                (Err(e), Expect::Refused(words)) => wrong.push(format!("{name}: refused \"{e}\", where the list expects \"{words}\"")),
                (Err(e), Expect::Volume(_)) => wrong.push(format!("{name}: refused: {e}")),
                (Ok(()), Expect::Refused(words)) => wrong.push(format!("{name}: built, where the list expects \"{words}\"")),
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        Ok(())
    });
}
