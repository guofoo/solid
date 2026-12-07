//! step3 (decisions N-109, N-133): every edge curve the kernel fits lies within the kernel's
//! approximation tolerance (`approx_tol_3d`, half the zone tolerance: 5e-6 mm) of both of its
//! faces, whichever operation made it.
//!
//! The fault: a fillet at the foot of a round boss, cut off by the flat side of the web, ends on
//! that side face; the edge where the fillet's torus meets the side face's plane was fitted by
//! `calc_rail_int_extended_edgeuse` (`blend::fillet_geom::p4`) to the fillet solver's tolerance,
//! four times the edge's (`TOL_FACTOR`, 4e-5 mm), and lay up to 2.3e-5 mm off the torus: a STEP
//! file that states 1e-5 mm could not be read back. A boolean fits the same kind of curve, by the
//! same routine (`flush_curve`), to 5e-6.
//!
//! Generated from lists, each cell a real body built through the facade:
//! - the fillet at a boss cut off by side faces (the designers' link and lever): the large end's
//!   and the boss's radius, the small end's radius (the web's half-width there), the distance
//!   between the centres, the step of the boss above the web, the fillet's radius, the junction
//!   on top or underneath;
//! - a fillet that ends on a slanted side face and on a round side face;
//! - the booleans' fitted pairs, as a guard that they stay where they are.
//!
//! Each cell that builds asserts, for every fitted edge of the body (a curve that is not a line
//! or a conic), the largest distance of its curve from each of its two faces, sampled at the 12
//! Gauss-Legendre points of each knot span and at the knots, against the tolerance. The distance
//! is the test's own: each face's surface is taken as the analytic surface the kernel recognises
//! (plane, cylinder or cone, sphere, torus, as the STEP writer does) and the point is inverted
//! onto it in closed form. A face that is not analytic is a finding. It asserts the body's volume
//! against the same body's volume before step3's change (`kernel_fitted_edges.volumes`) to 1e-9
//! relative, then 1e-8 (see [`VOLUME_REL`]): no face moves. A boss cell and a slanted cell are
//! also held to their hand figures. A cell that does not build is a refusal the list expects in
//! its words, never "built or refused".
use makepad_csg_brep::curve::curve::CurveKind;
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep::math::{Point3, Vec3};
use makepad_csg_brep::surface::cone::Cone;
use makepad_csg_brep::surface::sphere::Sphere;
use makepad_csg_brep::surface::surface::{Surface, SurfaceKind};
use makepad_csg_brep::surface::torus::Torus;
use makepad_csg_brep::topology::edgeuse::p1 as eu;
use makepad_csg_brep::topology::{edge, EdgeId, FaceId};
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guard, new_kernel, query, stack_size, BrepError, CancelToken};
use makepad_csg_cad::{Seg, Shape, Sketch};
use std::collections::HashMap;
use std::f64::consts::PI;

/// The kernel's approximation tolerance (`Tolerances::approx_tol_3d`): half the zone tolerance.
const TOL: f64 = 5e-6;
/// Kept fault 7 (decision N-141): where a fillet ends on a side face that a corner cuts
/// (`CalcFilletIntSideFace`: the slanted and the round wall here, not the boss's flat sides,
/// which `calc_rail_int_extended_edgeuse` cuts), the edge on the fillet's torus is held after its
/// fit to the fillet solver's tolerance (TOL_FACTOR times the edge's), as on main: the ball-fit
/// gate cannot solve its sections on such a seam refined to the kernel's. It lies up to 2.53e-5
/// mm off its torus, over the 1e-5 a STEP file states: a known problem. Only that cut is
/// allowed it ([`corner_cut`]); every other edge of those cells, a rail included, is held to TOL.
const SIDE_CUT: f64 = 4e-5;

/// Whether a fitted edge is the cut of the fillet by the wall it ends on (kept fault 7): an edge
/// of the fillet's torus that lies on the wall, judged at its middle (the wall of the slanted
/// cell is the plane through (0, 30, 3) leaning 10 degrees; of the round wall, the cylinder of
/// radius 50 about z). A rail lies on the plate or the boss, its middle millimetres off the wall.
fn corner_cut(c: &Cell, f: &Fitted) -> bool {
    let [x, y, z] = f.mid;
    let off = match c {
        Cell::Slanted { .. } => {
            let lean = 10f64.to_radians();
            (lean.cos() * (y - 30.) + lean.sin() * (z - 3.)).abs()
        }
        Cell::RoundWall { .. } => (x.hypot(y) - 50.).abs(),
        _ => return false,
    };
    off < 1e-3 && f.faces.iter().any(|x| x.0 == "torus")
}
/// The volume against the same body's before step3's change, relative. Not 1e-9: the measuring
/// step puts points on the intersection between the trace's, so an edge comes nearer its faces
/// (up to 2e-5 mm before) and the trim it bounds moves with it, by up to 6.3e-9 of the volume
/// in the first round; no face moves (decision N-138).
const VOLUME_REL: f64 = 1e-8;
/// Gauss-Legendre abscissae on [-1, 1], 12 points.
const GAUSS: [f64; 12] = [
    -0.981_560_634_246_719_3, -0.904_117_256_370_474_9, -0.769_902_674_194_304_7, -0.587_317_954_286_617_5,
    -0.367_831_498_998_180_2, -0.125_233_408_511_468_9, 0.125_233_408_511_468_9, 0.367_831_498_998_180_2,
    0.587_317_954_286_617_5, 0.769_902_674_194_304_7, 0.904_117_256_370_474_9, 0.981_560_634_246_719_3,
];

// ---- the analytic surfaces and the distance of a point from each ----------------------------

#[derive(Clone, Copy, Debug)]
enum Analytic {
    Plane { o: Point3, n: Vec3 },
    /// A cylinder or cone: the radius at height h along `z` from `o` is `r0 + h tan(a)`.
    Cone { o: Point3, z: Vec3, r0: f64, a: f64 },
    Sphere { o: Point3, r: f64 },
    Torus { o: Point3, z: Vec3, major: f64, minor: f64 },
}

impl Analytic {
    fn name(&self) -> &'static str {
        match self {
            Analytic::Plane { .. } => "plane",
            Analytic::Cone { a, .. } if *a == 0. => "cylinder",
            Analytic::Cone { .. } => "cone",
            Analytic::Sphere { .. } => "sphere",
            Analytic::Torus { .. } => "torus",
        }
    }

    /// The distance of `p` from the surface, in closed form.
    fn distance(&self, p: Point3) -> f64 {
        let along = |o: Point3, z: Vec3| {
            let d = p - o;
            let h = d.dot(z);
            (h, (d.dot(d) - h * h).max(0.).sqrt())
        };
        match *self {
            Analytic::Plane { o, n } => (p - o).dot(n).abs(),
            Analytic::Cone { o, z, r0, a } => {
                let (h, rad) = along(o, z);
                ((rad - (r0 + h * a.tan())) * a.cos()).abs()
            }
            Analytic::Sphere { o, r } => ((p - o).length() - r).abs(),
            Analytic::Torus { o, z, major, minor } => {
                let (h, rad) = along(o, z);
                ((rad - major).hypot(h) - minor).abs()
            }
        }
    }
}

fn recognise(k: &Kernel, s: &Surface) -> Option<Surface> {
    let net = match s.kind_with_nurb(k).ok()? {
        SurfaceKind::BSpline(net) => net,
        SurfaceKind::SurfOfRevolution(rev) => rev.base(),
        SurfaceKind::SurfOfExtrusion(ext) => ext.base(),
        _ => return None,
    };
    Cone::is_nurb_surface_cone(k, net, 1.)
        .ok()
        .flatten()
        .map(Surface::from)
        .or_else(|| Sphere::is_nurb_surface_sphere(k, net, 1.).ok().flatten().map(Surface::from))
        .or_else(|| Torus::is_nurb_surface_torus(k, net, 1.).ok().flatten().map(Surface::from))
}

/// The analytic surface of face `f`, as the STEP writer takes it; None for a face that is not.
fn analytic(k: &Kernel, b: &Body, f: FaceId) -> Result<Option<Analytic>, BrepError> {
    let face = b.face(f)?;
    let s = face.surface.as_ref().ok_or_else(|| BrepError::Kernel("a face without a surface".into()))?;
    if matches!(s.kind(), SurfaceKind::Plane(_)) || s.is_planar(k, 1e-10).is_ok_and(|p| p.is_planar) {
        let (at, du, dv) = s.evaluate_1st_derivatives(k, face.uv_domain.mid(), false, false)?;
        let n = du.cross(dv);
        return Ok(Some(Analytic::Plane { o: at, n: n / n.length() }));
    }
    let recognised = recognise(k, s);
    Ok(match recognised.as_ref().map_or(s.kind(), Surface::kind) {
        SurfaceKind::Cone(c) => {
            let f = c.rev().position();
            Some(Analytic::Cone { o: f.origin(), z: f.z_axis(), r0: c.base_radius(), a: c.semi_angle_deg().to_radians() })
        }
        SurfaceKind::Sphere(c) => Some(Analytic::Sphere { o: c.base().position().origin(), r: c.radius() }),
        SurfaceKind::Torus(c) => {
            let f = c.base().position();
            Some(Analytic::Torus { o: f.origin(), z: f.z_axis(), major: c.major_radius(), minor: c.minor_radius() })
        }
        _ => None,
    })
}

/// A fitted edge measured: its spans, and for each of its faces the surface's name and the largest
/// distance of the curve from it (None: the face is not analytic).
#[derive(Debug)]
struct Fitted {
    spans: usize,
    faces: Vec<(&'static str, Option<f64>)>,
    from: [f64; 3],
    to: [f64; 3],
    /// The point at the middle of its measured points.
    mid: [f64; 3],
}

impl Fitted {
    fn worst(&self) -> f64 {
        self.faces.iter().filter_map(|f| f.1).fold(0., f64::max)
    }
}

/// Every fitted edge of the body (a curve that is not a line or a conic), measured.
fn fitted_edges(k: &Kernel, b: &mut Body) -> Result<Vec<Fitted>, BrepError> {
    let mut out = Vec::new();
    for e in makepad_csg_brep::topology::brep::p1::edges(b, None)? {
        let Some(curve) = edge::curve(b, e)?.map(|c| c.copy(k)).transpose()? else { continue };
        let ivl = b.edge(e)?.interval;
        let (lo, hi) = (ivl.min(), ivl.max());
        let knots: Vec<f64> = match curve.kind() {
            CurveKind::Line(_) | CurveKind::Ellipse(_) | CurveKind::Hyperbola(_) | CurveKind::Parabola(_) => continue,
            CurveKind::BSpline(s) => {
                let mut ks: Vec<f64> = s.knots(None)?.0.into_iter().filter(|&t| t > lo && t < hi).collect();
                ks.insert(0, lo);
                ks.push(hi);
                ks
            }
            // not a B-spline: 16 even steps stand for its spans
            _ => (0..=16).map(|i| lo + (hi - lo) * i as f64 / 16.).collect(),
        };
        let mut points = Vec::new();
        for w in knots.windows(2) {
            let (a, c) = (w[0], w[1]);
            points.push(a);
            points.extend(GAUSS.iter().map(|g| a + (c - a) * (g + 1.) / 2.));
        }
        points.push(hi);
        let points = points.into_iter().map(|t| curve.evaluate_point(k, t)).collect::<Result<Vec<_>, _>>()?;
        let mut faces = Vec::new();
        let mut seen: Vec<FaceId> = Vec::new();
        for u in edge::edgeuses(b, e, None, None)? {
            if !eu::is_loop_edgeuse(b, u)? {
                continue;
            }
            // a face holds the edge through a use on each of its sides
            let Some(f) = eu::face(b, u)? else { continue };
            if seen.contains(&f) {
                continue;
            }
            seen.push(f);
            match analytic(k, b, f)? {
                Some(s) => faces.push((s.name(), Some(points.iter().map(|&p| s.distance(p)).fold(0., f64::max)))),
                None => faces.push(("not analytic", None)),
            }
        }
        let arr = |p: Point3| [p.x, p.y, p.z];
        out.push(Fitted { spans: knots.len() - 1, faces, from: arr(points[0]), to: arr(points[points.len() - 1]), mid: arr(points[points.len() / 2]) });
        let _: EdgeId = e;
    }
    Ok(out)
}

// ---- the bodies ---------------------------------------------------------------------------------

/// The web's thickness (the designer's link).
const WEB: f64 = 6.;

fn frame(z: f64) -> Frame {
    Frame { origin: [0., 0., z], u: [1., 0., 0.], v: [0., 1., 0.] }
}

fn prism(k: &mut Kernel, shape: Shape, z0: f64, height: f64) -> Result<Body, BrepError> {
    ops::extrude(k, &Sketch::new(vec![shape]), &frame(z0), [0., 0., 1.], height)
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
    ops::extrude(k, &outline, &frame(-WEB / 2.), [0., 0., 1.], WEB)
}

/// The edges of `b` at height `z` on the circle of radius `r` about (cx, cy), whose middle
/// passes `keep`.
fn circle_edges(k: &Kernel, b: &mut Body, z: f64, c: [f64; 2], r: f64, keep: impl Fn([f64; 3]) -> bool) -> Result<Vec<EdgeId>, BrepError> {
    Ok(query::edges(k, b)?
        .into_iter()
        .filter(|e| (e.mid[2] - z).abs() < 1e-7 && ((e.mid[0] - c[0]).hypot(e.mid[1] - c[1]) - r).abs() < 1e-6 && keep(e.mid))
        .map(|e| e.id)
        .collect())
}

/// A cell of the table: a body, and the fillet to run on it (edges, radius), if any.
struct Built {
    body: Body,
    fillet: Option<(Vec<EdgeId>, f64)>,
}

#[derive(Clone, Debug)]
enum Cell {
    /// The fillet at a boss cut off by side faces.
    Boss { large: f64, small: f64, distance: f64, step: f64, radius: f64, top: bool },
    /// A plate with a boss flush against a wall slanted 10 degrees, cut by it; the fillet at the
    /// boss's foot ends on the wall.
    Slanted { boss: f64, radius: f64 },
    /// A disc with a boss on its rim, cut by the disc's round wall; the fillet ends on the wall.
    RoundWall { boss: f64, radius: f64 },
    /// A boolean's fitted pair.
    Boolean(&'static str),
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cell::Boss { large, small, distance, step, radius, top } => write!(
                f,
                "boss {large} small {small} distance {distance} step {step} R{radius} {}",
                if *top { "top" } else { "underneath" }
            ),
            Cell::Slanted { boss, radius } => write!(f, "a boss {boss} flush against a 10 degree wall R{radius}"),
            Cell::RoundWall { boss, radius } => write!(f, "a boss {boss} against a cylinder's wall R{radius}"),
            Cell::Boolean(name) => write!(f, "{name}"),
        }
    }
}

const LARGE: [f64; 4] = [15., 18., 25., 28.];
const SMALL: [f64; 3] = [5., 10., 12.];
const DISTANCE: [f64; 3] = [60., 110., 140.];
const STEP: [f64; 3] = [3., 4., 7.];
const RADIUS: [f64; 3] = [1., 2., 3.];
const SIDE_BOSS: [f64; 2] = [10., 15.];
const BOOLEANS: [&str; 4] = [
    "a cylinder through a cylinder",
    "a plane through a cone off its axis",
    "a plane through a torus off its axis",
    "a torus through a cylinder",
];

fn cells() -> Vec<Cell> {
    let mut out = Vec::new();
    for large in LARGE {
        for small in SMALL {
            for distance in DISTANCE {
                for step in STEP {
                    for radius in RADIUS {
                        for top in [true, false] {
                            out.push(Cell::Boss { large, small, distance, step, radius, top });
                        }
                    }
                }
            }
        }
    }
    for boss in SIDE_BOSS {
        for radius in RADIUS {
            out.push(Cell::Slanted { boss, radius });
            out.push(Cell::RoundWall { boss, radius });
        }
    }
    out.extend(BOOLEANS.map(Cell::Boolean));
    out
}

fn build(k: &mut Kernel, c: &Cell) -> Result<Built, BrepError> {
    match *c {
        Cell::Boss { large, small, distance, step, radius, top } => {
            let web = web(k, large, small, distance)?;
            let boss = prism(k, Shape::Circle { center: [0., 0.], r: large }, -WEB / 2. - step, WEB + 2. * step)?;
            let mut body = ops::boolean(k, BoolMode::Union, web, boss)?;
            let z = if top { WEB / 2. } else { -WEB / 2. };
            let picks = circle_edges(k, &mut body, z, [0., 0.], large, |m| m[0] > 0.)?;
            Ok(Built { body, fillet: Some((picks, radius)) })
        }
        Cell::Slanted { boss, radius } => {
            // the plate x -40..40, y -30..30, z -3..3; the boss on (0, 30), up 4 above the plate;
            // a wall through the plate's edge y = 30 at the plate's top, leaning out 10 degrees
            let plate = prism(k, Shape::Rect { center: [0., 0.], size: [80., 60.], corner: 0., chamfer: 0. }, -3., 6.)?;
            let post = prism(k, Shape::Circle { center: [0., 30.], r: boss }, -3., 10.)?;
            let body = ops::boolean(k, BoolMode::Union, plate, post)?;
            let lean = 10f64.to_radians();
            let wall = Frame { origin: [0., 30., 3.], u: [1., 0., 0.], v: [0., -lean.sin(), lean.cos()] };
            let cutter = ops::extrude(k, &Sketch::new(vec![Shape::Rect { center: [0., 0.], size: [200., 200.], corner: 0., chamfer: 0. }]), &wall, [0., lean.cos(), lean.sin()], 100.)?;
            let mut body = ops::boolean(k, BoolMode::Difference, body, cutter)?;
            let picks = circle_edges(k, &mut body, 3., [0., 30.], boss, |m| m[1] < 30.)?;
            Ok(Built { body, fillet: Some((picks, radius)) })
        }
        Cell::RoundWall { boss, radius } => {
            // the disc of radius 50, z -3..3; the boss on its rim at (50, 0), up 4 above it; cut
            // by the disc's own wall
            let disc = prism(k, Shape::Circle { center: [0., 0.], r: 50. }, -3., 6.)?;
            let post = prism(k, Shape::Circle { center: [50., 0.], r: boss }, -3., 10.)?;
            let body = ops::boolean(k, BoolMode::Union, disc, post)?;
            let wall = prism(k, Shape::Circle { center: [0., 0.], r: 50. }, -10., 30.)?;
            let mut body = ops::boolean(k, BoolMode::Intersection, body, wall)?;
            let picks = circle_edges(k, &mut body, 3., [50., 0.], boss, |m| m[0] < 50.)?;
            Ok(Built { body, fillet: Some((picks, radius)) })
        }
        Cell::Boolean(name) => {
            let body = match name {
                "a cylinder through a cylinder" => {
                    // a bar of radius 10 along z, a bore of radius 6 along x, 3 off its axis
                    let bar = prism(k, Shape::Circle { center: [0., 0.], r: 10. }, -30., 60.)?;
                    let bore = ops::extrude(k, &Sketch::new(vec![Shape::Circle { center: [3., 0.], r: 6. }]), &Frame { origin: [-40., 0., 0.], u: [0., 1., 0.], v: [0., 0., 1.] }, [1., 0., 0.], 80.)?;
                    ops::boolean(k, BoolMode::Difference, bar, bore)?
                }
                "a plane through a cone off its axis" => {
                    // a cone of radius 20 to 5 over 30 about y, cut by the plane x = 6
                    let cone = ops::make_cone(k, 20., 5., 30.)?;
                    let mut block = ops::make_box(k, [60., 60., 60.])?;
                    ops::place(k, &mut block, [36., 0., 0.], [0., 0., 0.])?;
                    ops::boolean(k, BoolMode::Difference, cone, block)?
                }
                "a plane through a torus off its axis" => {
                    // a torus 30 / 8 about y, cut by the plane x = 25
                    let torus = ops::make_torus(k, 30., 8.)?;
                    let mut block = ops::make_box(k, [100., 100., 100.])?;
                    ops::place(k, &mut block, [75., 0., 0.], [0., 0., 0.])?;
                    ops::boolean(k, BoolMode::Difference, torus, block)?
                }
                _ => {
                    // a torus 30 / 8 about y, a rod of radius 5 along x through its tube at (y, z) = (2, 30)
                    let torus = ops::make_torus(k, 30., 8.)?;
                    let rod = ops::extrude(k, &Sketch::new(vec![Shape::Circle { center: [2., 30.], r: 5. }]), &Frame { origin: [-60., 0., 0.], u: [0., 1., 0.], v: [0., 0., 1.] }, [1., 0., 0.], 120.)?;
                    ops::boolean(k, BoolMode::Union, torus, rod)?
                }
            };
            Ok(Built { body, fillet: None })
        }
    }
}

/// The refusals the list expects, by cell; each cell is one placement of its body. A boss of
/// radius 15 cut by the slanted wall: the merge of the fillet is not a closed solid, as on main
/// (placed otherwise, the same body builds some of its radii: kept fault 8 in kernel_faults.rs). (With the side-face cut refined to the
/// kernel's tolerance, step3's second round, the fillets of 1 and 2 built, to their hand
/// figures; that cut is held to the solver's tolerance since decision N-141, kept fault 7.)
/// Every other cell builds.
fn expected_refusal(c: &Cell) -> Option<&'static str> {
    matches!(c, Cell::Slanted { boss, .. } if *boss == 15.)
        .then_some("Fillet Merge Failure: Result Is Not A Closed Manifold Solid")
}

// ---- hand figures -------------------------------------------------------------------------------

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += if i % 2 == 1 { 4. } else { 2. } * f(a + i as f64 * h);
    }
    s * h / 3.
}

/// A boss cell's volume by hand (kernel2's figure, `kernel_tangent_end.rs`): the web's outline
/// (the tangent band and the two circles' outer arcs) times its thickness, the boss's two steps,
/// and the fill of the concave fillet on the whole junction: at a distance u from the boss's
/// wall the fillet stands h(u) = R - √(R² - (R - u)²) over the web's face, which at a radius
/// ρ = b + u spans the angle 2 (π/2 - a - acos(b / ρ)) between the two side lines; by Simpson's
/// rule in s = √u.
fn boss_by_hand(large: f64, small: f64, d: f64, step: f64, rr: f64) -> f64 {
    let a = ((large - small) / d).asin();
    let outline = (d * d - (large - small).powi(2)).sqrt() * (large + small) + large * large * (PI / 2. + a) + small * small * (PI / 2. - a);
    let fill = simpson(
        |s| {
            let u = s * s;
            let h = rr - s * (2. * rr - u).max(0.).sqrt();
            h * (large + u) * 2. * (PI / 2. - a - (large / (large + u)).acos()) * 2. * s
        },
        0.,
        rr.sqrt(),
        4000,
    );
    outline * WEB + PI * large * large * 2. * step + fill
}

/// A slanted cell's volume by hand: the plate 80 x 60 x 6; the boss of radius b on (0, 30) from
/// z = -3 to 7 where the wall keeps it (y - 30 < tan 10° (3 - z): a segment of its disc at each
/// height), less the half of it inside the plate; and the fillet's fill at the boss's foot, kept
/// where y - 30 < -w tan 10° at the height w above the plate: at a radius ρ an arc of
/// 2 acos(w tan 10° / ρ), over the fillet's section b ≤ ρ ≤ b + u(w),
/// u(w) = R - √(R² - (R - w)²); by Simpson's rule (in s = √w for the fill).
fn slanted_by_hand(b: f64, rr: f64) -> f64 {
    let t = 10f64.to_radians().tan();
    let segment = |c: f64| {
        if c >= b {
            PI * b * b
        } else if c <= -b {
            0.
        } else {
            PI * b * b / 2. + c * (b * b - c * c).sqrt() + b * b * (c / b).asin()
        }
    };
    let boss = simpson(|z| segment(t * (3. - z)), -3., 7., 4000);
    let ring = |w: f64| {
        let u = rr - (rr * rr - (rr - w).powi(2)).max(0.).sqrt();
        if u <= 0. {
            return 0.;
        }
        simpson(|r| r * 2. * (t * w / r).min(1.).acos(), b, b + u, 400)
    };
    let fill = simpson(|s| ring(s * s) * 2. * s, 0., rr.sqrt(), 2000);
    80. * 60. * 6. + boss - 3. * PI * b * b + fill
}

/// The cell's volume by hand, where the table has one.
fn by_hand(c: &Cell) -> Option<f64> {
    match *c {
        Cell::Boss { large, small, distance, step, radius, .. } => Some(boss_by_hand(large, small, distance, step, radius)),
        Cell::Slanted { boss, radius } => Some(slanted_by_hand(boss, radius)),
        _ => None,
    }
}

/// How far a body may be from its hand figure: Simpson's rule and the fillet's own fit (the
/// bodies before step3 were within 1.2e-4 mm3 of theirs).
const HAND: f64 = 2e-4;

/// The volumes before step3's change, by cell.
fn volumes_before() -> HashMap<String, f64> {
    include_str!("kernel_fitted_edges.volumes")
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (name, v) = l.rsplit_once('\t').unwrap();
            (name.to_string(), v.parse().unwrap())
        })
        .collect()
}

/// What one cell came to.
struct Outcome {
    /// None: as the list says; else what is wrong.
    wrong: Option<String>,
    volume: Option<f64>,
    fitted: Vec<Fitted>,
    /// How far the volume moved from before, relative.
    moved: f64,
    /// The largest distance of a corner cut held to [`SIDE_CUT`] (kept fault 7).
    side_cut: f64,
}

fn check(c: &Cell, before: &HashMap<String, f64>) -> Result<Outcome, BrepError> {
    let mut k = new_kernel();
    let Built { mut body, fillet } = build(&mut k, c)?;
    let made = match &fillet {
        Some((picks, _)) if picks.len() != 2 && !matches!(c, Cell::Slanted { .. } | Cell::RoundWall { .. }) => {
            return Ok(Outcome { wrong: Some(format!("{c}: {} edges of the junction found", picks.len())), volume: None, fitted: Vec::new(), moved: 0., side_cut: 0. })
        }
        Some((picks, _)) if picks.is_empty() => {
            return Ok(Outcome { wrong: Some(format!("{c}: no edge of the junction found")), volume: None, fitted: Vec::new(), moved: 0., side_cut: 0. })
        }
        Some((picks, radius)) => ops::fillet(&mut k, &mut body, picks, *radius),
        None => Ok(()),
    };
    match (made, expected_refusal(c)) {
        (Err(e), Some(words)) => {
            let said = format!("{e}");
            let wrong = (!said.contains(words)).then(|| format!("{c}: refused \"{said}\", where the list expects \"{words}\""));
            Ok(Outcome { wrong, volume: None, fitted: Vec::new(), moved: 0., side_cut: 0. })
        }
        (Err(e), None) => Ok(Outcome { wrong: Some(format!("{c}: refused: {e}")), volume: None, fitted: Vec::new(), moved: 0., side_cut: 0. }),
        (Ok(()), Some(words)) => Ok(Outcome { wrong: Some(format!("{c}: built, where the list expects the refusal \"{words}\"")), volume: None, fitted: Vec::new(), moved: 0., side_cut: 0. }),
        (Ok(()), None) => {
            let volume = query::volume_area(&k, &mut body, 1e-11)?.0;
            let fitted = fitted_edges(&k, &mut body)?;
            let mut wrong = Vec::new();
            let hand = by_hand(c);
            let mut moved = 0.;
            match (before.get(&c.to_string()), hand) {
                (Some(&v), _) if ((volume - v) / v).abs() <= VOLUME_REL => moved = (volume - v) / v,
                (Some(&v), _) => wrong.push(format!("volume {volume:.9} for {v:.9} before ({:+.2e} relative)", (volume - v) / v)),
                (None, Some(_)) => {}
                (None, None) => wrong.push(format!("volume {volume:.9}: no volume before for this cell")),
            }
            if let Some(h) = hand {
                if (volume - h).abs() > HAND {
                    wrong.push(format!("volume {volume:.9} for {h:.9} by hand"));
                }
            }
            if fitted.is_empty() && !matches!(c, Cell::Boolean(_)) {
                wrong.push("no fitted edge".into());
            }
            for f in &fitted {
                let tol = if corner_cut(c, f) { SIDE_CUT } else { TOL };
                if f.faces.len() != 2 || f.faces.iter().any(|x| x.1.is_none_or(|d| d > tol)) {
                    wrong.push(format!(
                        "the edge {:.3?} -> {:.3?} ({} spans) lies {}",
                        f.from,
                        f.to,
                        f.spans,
                        f.faces.iter().map(|(n, d)| match d { Some(d) => format!("{d:.2e} mm off its {n}"), None => format!("on a face that is {n}") }).collect::<Vec<_>>().join(", ")
                    ));
                }
            }
            let wrong = (!wrong.is_empty()).then(|| format!("{c}: {}", wrong.join("; ")));
            let side_cut = fitted.iter().filter(|f| corner_cut(c, f)).map(Fitted::worst).fold(0., f64::max);
            Ok(Outcome { wrong, volume: Some(volume), fitted, moved, side_cut })
        }
    }
}

/// Every cell, run on four threads, each taking the next cell not yet taken; with the cell.
fn run_table(table: Vec<Cell>) -> Vec<(Cell, Result<Outcome, String>)> {
    let before = std::sync::Arc::new(volumes_before());
    let table = std::sync::Arc::new(table);
    let next = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (send, receive) = std::sync::mpsc::channel();
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let (table, next, send, before) = (table.clone(), next.clone(), send.clone(), before.clone());
            std::thread::Builder::new()
                .stack_size(stack_size())
                .spawn(move || {
                    while let Some(c) = table.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).cloned() {
                        let r = guard::guarded(stack_size(), &CancelToken::new(), None, || check(&c, &before));
                        let _ = send.send((c, r.map_err(|e| format!("the case could not be built: {e}"))));
                    }
                })
                .unwrap()
        })
        .collect();
    drop(send);
    let out: Vec<_> = receive.into_iter().collect();
    for w in workers {
        w.join().unwrap();
    }
    out
}

#[test]
fn every_fitted_edge_lies_on_both_its_faces() {
    let table = cells();
    let n = table.len();
    let out = run_table(table);
    let (mut edges, mut spans, mut worst, mut built, mut moved) = (0, 0, 0f64, 0, 0f64);
    let (mut side_cut, mut over, mut cuts) = (0f64, 0, 0);
    let mut wrong = Vec::new();
    for (c, r) in &out {
        match r {
            Ok(o) => {
                built += usize::from(o.volume.is_some());
                if o.moved.abs() > moved.abs() {
                    moved = o.moved;
                }
                edges += o.fitted.len();
                spans += o.fitted.iter().map(|f| f.spans).sum::<usize>();
                side_cut = side_cut.max(o.side_cut);
                cuts += o.fitted.iter().filter(|f| corner_cut(c, f)).count();
                over += o.fitted.iter().filter(|f| f.worst() > 1e-5).count();
                let held = |f: &&Fitted| !corner_cut(c, f);
                worst = o.fitted.iter().filter(held).map(Fitted::worst).fold(worst, f64::max);
                if let Some(w) = &o.wrong {
                    wrong.push(w.clone());
                }
            }
            Err(e) => wrong.push(format!("{c}: {e}")),
        }
    }
    eprintln!("{n} cells, {built} built, the largest volume moved {moved:+.2e} relative; {edges} fitted edges of {spans} spans; the largest distance of a fitted edge from a face {worst:.3e} mm, of a corner cut (fault 7) {side_cut:.3e} mm ({cuts} such edges); {over} edges over 1e-5 mm");
    assert!(wrong.is_empty(), "{} of {n} cells are not as the list says:\n{}", wrong.len(), wrong.join("\n"));
}

/// The volume of every cell that builds, one line each, for `kernel_fitted_edges.volumes`: run on
/// the kernel before step3's change.
#[test]
#[ignore = "writes the volumes before step3's change; run by hand"]
fn record_the_volumes() {
    let mut lines: Vec<String> = run_table(cells())
        .into_iter()
        .filter_map(|(c, r)| r.ok()?.volume.map(|v| format!("{c}\t{v:.17e}")))
        .collect();
    lines.sort();
    println!("{}", lines.join("\n"));
}

/// One step to the side of step3 (reported, not held): a chamfer that ends on a side face; a
/// fillet along the edge where a slanted plane cuts a cylinder (a fitted spine); the kept faults 2
/// and 3 of `kernel_faults.rs` (a cylinder drilled across, a frustum cut along its axis). Prints
/// each body's fitted edges' largest distance from each kind of face.
#[test]
#[ignore = "a probe: prints the distances one step to the side; run by hand"]
fn one_step_to_the_side() {
    type Make = fn(&mut Kernel) -> Result<Body, BrepError>;
    fn chamfered(k: &mut Kernel, large: f64, small: f64, d: f64, step: f64, size: f64, top: bool) -> Result<Body, BrepError> {
        let Built { mut body, fillet } = build(k, &Cell::Boss { large, small, distance: d, step, radius: size, top })?;
        ops::chamfer(k, &mut body, &fillet.unwrap().0, size)?;
        Ok(body)
    }
    fn slanted_cut(k: &mut Kernel, radius: f64) -> Result<Body, BrepError> {
        // a cylinder of radius 10 along z, cut by a plane through the origin leaning 30 degrees
        let bar = prism(k, Shape::Circle { center: [0., 0.], r: 10. }, -20., 40.)?;
        let lean = 30f64.to_radians();
        let plane = Frame { origin: [0., 0., 0.], u: [0., 1., 0.], v: [lean.cos(), 0., lean.sin()] };
        let n = [-lean.sin(), 0., lean.cos()];
        let cutter = ops::extrude(k, &Sketch::new(vec![Shape::Rect { center: [0., 0.], size: [100., 100.], corner: 0., chamfer: 0. }]), &plane, n, 50.)?;
        let mut body = ops::boolean(k, BoolMode::Difference, bar, cutter)?;
        let picks: Vec<EdgeId> = query::edges(k, &mut body)?.into_iter().filter(|e| (n[0] * e.mid[0] + n[2] * e.mid[2]).abs() < 1e-6 && (e.mid[0].hypot(e.mid[1]) - 10.).abs() < 1e-6).map(|e| e.id).collect();
        ops::fillet(k, &mut body, &picks, radius)?;
        Ok(body)
    }
    fn drilled(k: &mut Kernel) -> Result<Body, BrepError> {
        let stock = ops::make_cylinder(k, 10., 40.)?;
        let mut drill = ops::make_cylinder(k, 2., 40.)?;
        ops::place(k, &mut drill, [0.; 3], [90., 0., 0.])?;
        ops::boolean(k, BoolMode::Difference, stock, drill)
    }
    fn frustum(k: &mut Kernel, d: f64) -> Result<Body, BrepError> {
        let cone = ops::make_cone(k, 10., 5., 20.)?;
        let mut slab = ops::make_box(k, [40., 40., 40.])?;
        ops::place(k, &mut slab, [20. + d, 0., 0.], [0.; 3])?;
        ops::boolean(k, BoolMode::Difference, cone, slab)
    }
    let probes: Vec<(&str, Make)> = vec![
        ("a chamfer 1 at boss 15 small 5 distance 60 step 3, top", |k| chamfered(k, 15., 5., 60., 3., 1., true)),
        ("a chamfer 2 at boss 28 small 12 distance 140 step 7, top", |k| chamfered(k, 28., 12., 140., 7., 2., true)),
        ("a chamfer 3 at boss 25 small 10 distance 110 step 4, underneath", |k| chamfered(k, 25., 10., 110., 4., 3., false)),
        ("a fillet 2 along a cylinder cut by a 30 degree plane", |k| slanted_cut(k, 2.)),
        ("a fillet 1 along a cylinder cut by a 30 degree plane", |k| slanted_cut(k, 1.)),
        ("fault 2: a cylinder r 10 drilled across by r 2 along z", drilled),
        ("fault 3: a frustum cut at x = 3", |k| frustum(k, 3.)),
        ("fault 3: a frustum cut at x = 6", |k| frustum(k, 6.)),
    ];
    for (name, make) in probes {
        let r = guard::guarded(stack_size(), &CancelToken::new(), None, || {
            let mut k = new_kernel();
            let mut body = make(&mut k)?;
            let volume = query::volume_area(&k, &mut body, 1e-11)?.0;
            let fitted = fitted_edges(&k, &mut body)?;
            let mut by_kind: Vec<(&str, f64, usize)> = Vec::new();
            for f in &fitted {
                for (n, d) in &f.faces {
                    let d = d.unwrap_or(f64::NAN);
                    match by_kind.iter_mut().find(|x| x.0 == *n) {
                        Some(x) => {
                            x.1 = x.1.max(d);
                            x.2 += 1;
                        }
                        None => by_kind.push((n, d, 1)),
                    }
                }
            }
            let spans: usize = fitted.iter().map(|f| f.spans).sum();
            Ok(format!(
                "volume {volume:.9}; {} fitted edges of {spans} spans; largest distance {}",
                fitted.len(),
                by_kind.iter().map(|(n, d, c)| format!("from a {n} {d:.2e} mm ({c} uses)")).collect::<Vec<_>>().join(", ")
            ))
        });
        println!("SIDE {name}: {}", r.unwrap_or_else(|e| format!("refused: {e}")));
    }
}
