//! Real Shells sketched far from the origin (review CQ's third read, N-658): a table generated
//! from the list of stocks and the list of places, each stock sketched with its outline at the
//! place (not placed there afterwards), built exact or not, and checked against a hand figure.
//!
//! The kernel's law V check bounds a plane against a plane over the whole face with a rounding
//! allowance counted step by step (`plane_face_within` in `vendor/csg_brep_model`): about
//! `8u X` at a distance `X` from the origin, which is all of the 1e-6 mm tolerance only beyond
//! 1.1e9 mm. Before the count the allowance was `128u (|p| + |origin| + ...)`, about `256u X`,
//! and the review's ten rows (from 3.5e7 mm) fell to triangles; with it put back, this table's
//! box rows from 3.52e7 mm go red.
//!
//! Every row that `ready8b` built exact is exact here. The rows that are not exact say why, in
//! the words of the build; their triangle figures are not held (the chamfered cylinder's at
//! 1e7 mm is 19% over: a known problem of the triangle route far out, not of this check), but
//! for the chamfered posts at 1e6 mm, where the Chamfer is cut at its size on the exact post's
//! triangles before the Shell (`chamfersize1`, decisions N-640, N-663): their words are the
//! build's reason inside the chain's sentence, and their figures hold the hand figure.

use solid_engine::*;
use std::f64::consts::{PI, SQRT_2};
use std::time::Duration;

/// The unit roundoff of an f64, `2^-53`.
const U: f64 = f64::EPSILON / 2.;

#[derive(Clone, Copy, Debug)]
enum Stock {
    /// Rectangle 128 x 96 centred at (X, 0), Extrude 64, Shell 4 open at the top (+Z).
    Plain4,
    /// The same, wall 8.
    Plain8,
    /// Rectangle 96 x 128 centred at (X, 0), Extrude 64, Fillet 16 on the edge along X at
    /// Y = -64, Z = 64, Shell 8 open at the +X end.
    Fillet8,
    /// Circle of radius 12 at (X, 0), Extrude 20, Chamfer 1.5 on the top edge, Shell 2 open
    /// at the bottom (-Z).
    Chamfer2,
    /// The same post sketched at (0, X), along the sketch's v axis.
    Chamfer2V,
    /// Rectangle 10 x 24 from (0, X) on the sketch's v axis, Revolve 360 about that axis
    /// (a cylinder of radius 10 from Y = X to X + 24), Shell 2 open at the top (+Y).
    Turn2,
}

const STOCKS: [Stock; 6] = [
    Stock::Plain4,
    Stock::Plain8,
    Stock::Fillet8,
    Stock::Chamfer2,
    Stock::Chamfer2V,
    Stock::Turn2,
];

/// The places the brief names, with the review's own (3.5e7 for the fillet, 3.52e7 and 3.6e7
/// for the boxes) beside them, and the origin as the control.
const PLACES: [f64; 10] = [0., 1e5, 1e6, 1e7, 3.5e7, 3.52e7, 3.6e7, 5e7, 1e8, -1e8];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Want {
    Exact,
    /// Triangles, with these words as the reason.
    Triangles(&'static str),
    /// Triangles, the Chamfer cut at its size on the exact stock's triangles (link 2 of the
    /// chain of N-640, N-663): these words are the reason inside the chain's sentence, and the
    /// shown figures hold the hand figures within their doubt.
    AtSize(&'static str),
    /// No body, with these words.
    Refused(&'static str),
}

const NOT_VERIFIED: &str = "the exact kernel could not verify a normal offset of 2 mm on every shell face";
const UNPROVED: &str =
    "the exact kernel could not verify a normal offset of 2 mm on every shell face (one is on its \
     offset at its middle and not proven over the whole face)";
const TRIANGLE_CHECK: &str = "the exact surface failed its triangle check";
const NO_OFFSET: &str = "the exact kernel could not offset the shell walls inward by 2 mm";
const NOT_CLOSED: &str = "The shell walls do not close. Change the thickness or choose another opening.";

/// The chain's sentence round the build's reason where a Chamfer is cut at its size in
/// triangles on the exact body before it (`chain_words` in `mesh_engine.rs`).
const NOT_TAKEN: &str = "The exact body was not taken (";
const CUT_AT_SIZE: &str = "), so the Chamfer is cut at its size in triangles on the exact body before it.";

/// The build's reason, and whether the chain's sentence is round it.
fn reason_of(why: &str) -> (&str, bool) {
    match why
        .strip_prefix(NOT_TAKEN)
        .and_then(|w| w.strip_suffix(CUT_AT_SIZE))
    {
        Some(inner) => (inner, true),
        None => (why, false),
    }
}

/// What each row builds on this branch. `ready8b`'s check builds the same routes, except the
/// rows marked "count", which were triangles there or on this branch's round 3 (the review's
/// rows among them), and the chamfered cylinder's words at 1e7 mm, which are new.
fn want(stock: Stock, x: f64) -> Want {
    use Want::*;
    match stock {
        Stock::Plain4 if x.abs() >= 1e8 => Triangles(TRIANGLE_CHECK),
        // count: 5e7
        Stock::Plain4 => Exact,
        // count: 3.52e7, 3.6e7, 5e7, 1e8
        Stock::Plain8 => Exact,
        // count: 3.5e7 to 1e8
        Stock::Fillet8 => Exact,
        Stock::Chamfer2 => match x.abs() {
            a if a <= 1e5 => Exact,
            // The kernel's offset bevel, its control points stored 1e6 mm out, is turned
            // 6.9e-10 rad from the stock's cone: beyond `ANGLE`, rightly refused. At 1e7 the
            // bevel is on its offset at its middle and is not proven over the whole face.
            // At 1e6 the chain cuts the Chamfer at its size on the exact post's triangles and
            // the Shell is built on them; from 1e7 the Shell on that cut does not close and
            // the part is built in triangles alone, with the build's own words.
            a if a <= 1e6 => AtSize(NOT_VERIFIED),
            a if a <= 1e7 => Triangles(UNPROVED),
            a if a < 5e7 => Triangles(NO_OFFSET),
            _ => Refused(NOT_CLOSED),
        },
        // From 1e7 mm the kernel's floor plane is turned 2.4e-10 rad and its offset 1.2e-10 rad
        // from it: beyond `ANGLE`, rightly refused; or the exact body fails its triangle check.
        // count (the cone's reference on the revolution's axis): 1e5, which this branch's
        // round 3 refused, charging the recognised axis's 9.7e-12 rad in the angle bound it
        // added; `ready8b` built it exact.
        Stock::Chamfer2V => match x.abs() {
            a if a <= 1e5 => Exact,
            // As the post along X: at 1e6 the chain's cut, from 1e7 triangles alone.
            a if a <= 1e6 => AtSize(TRIANGLE_CHECK),
            a if a <= 1e7 => Triangles(TRIANGLE_CHECK),
            a if a < 5e7 => Triangles(NOT_VERIFIED),
            _ => Refused(NOT_CLOSED),
        },
        Stock::Turn2 => match x {
            a if a.abs() <= 1e6 => Exact,
            1e7 | 5e7 => Triangles(NOT_VERIFIED),
            _ => Triangles(TRIANGLE_CHECK),
        },
    }
}

fn ext(outline: Outline, height: f64) -> Solid {
    Solid::Extrude {
        profile: Profile {
            outlines: vec![outline],
        },
        plane: Plane::Xy,
        height,
        both: false,
    }
}

fn shell(solid: Solid, thickness: f64, point: P3, normal: P3) -> Solid {
    Solid::Shell {
        solid: Box::new(solid),
        thickness,
        open: vec![FacePick { point, normal }],
    }
}

fn post_at(x: f64, y: f64) -> Solid {
    let post = ext(
        Outline::Circle {
            center: [x, y],
            radius: 12.,
        },
        20.,
    );
    let bevel = Solid::Chamfer {
        solid: Box::new(post),
        size: 1.5,
        edges: vec![[x + 12., y, 20.]],
    };
    shell(bevel, 2., [x, y, 0.], [0., 0., -1.])
}

fn part(stock: Stock, x: f64) -> Solid {
    match stock {
        Stock::Plain4 | Stock::Plain8 => {
            let t = if matches!(stock, Stock::Plain4) { 4. } else { 8. };
            let block = ext(
                Outline::Rect {
                    center: [x, 0.],
                    size: [128., 96.],
                },
                64.,
            );
            shell(block, t, [x, 0., 64.], [0., 0., 1.])
        }
        Stock::Fillet8 => {
            let block = ext(
                Outline::Rect {
                    center: [x, 0.],
                    size: [96., 128.],
                },
                64.,
            );
            let round = Solid::Fillet {
                solid: Box::new(block),
                radius: 16.,
                edges: vec![[x, -64., 64.]],
            };
            shell(round, 8., [x + 48., 0., 32.], [1., 0., 0.])
        }
        Stock::Chamfer2 | Stock::Chamfer2V => {
            let (cx, cy) = if matches!(stock, Stock::Chamfer2) {
                (x, 0.)
            } else {
                (0., x)
            };
            post_at(cx, cy)
        }
        Stock::Turn2 => {
            let side = [[10., x], [10., x + 24.], [0., x + 24.]];
            let profile = Profile {
                outlines: vec![Outline::Path {
                    start: [0., x],
                    segments: side.into_iter().map(|to| Segment::Line { to }).collect(),
                }],
            };
            let turn = Solid::Revolve {
                profile,
                plane: Plane::Xy,
                angle: 360.,
            };
            shell(turn, 2., [2., x + 24., 0.], [0., 1., 0.])
        }
    }
}

/// Volume and area by hand.
fn hand(stock: Stock) -> (f64, f64) {
    match stock {
        // A box of section A = 128 x 96 and length L = 64, its cavity of section B (the
        // rectangle inset by t) and depth L - t: V = AL - B(L - t), area = 2A + PL + Q(L - t)
        // (P, Q the perimeters), the top's B taken off the outside and put back as the floor.
        Stock::Plain4 | Stock::Plain8 => {
            let t = if matches!(stock, Stock::Plain4) { 4. } else { 8. };
            let (a, p) = (128. * 96., 2. * (128. + 96.));
            let (w, d) = (128. - 2. * t, 96. - 2. * t);
            let (b, q) = (w * d, 2. * (w + d));
            (a * 64. - b * (64. - t), 2. * a + p * 64. + q * (64. - t))
        }
        // A prism along X of length 96 and section 128 x 64 with one corner rounded 16; the
        // cavity's section is inset by 8 (112 x 48, its corner rounded 8), 88 long.
        Stock::Fillet8 => {
            let corner = |r: f64| (1. - PI / 4.) * r * r;
            let a = 128. * 64. - corner(16.);
            let p = 2. * (128. + 64.) - 2. * 16. + PI * 16. / 2.;
            let b = 112. * 48. - corner(8.);
            let q = 2. * (112. + 48.) - 2. * 8. + PI * 8. / 2.;
            (a * 96. - b * 88., 2. * a + p * 96. + q * 88.)
        }
        // A post of radius r = 12 and height h = 20 with its top edge cut at 45 degrees by c;
        // the cavity, open at the bottom, has radius r - t, height h - t and its bevel
        // c - t (2 - sqrt 2) (the stock's bevel moved in by t). By Pappus, a bevel of leg c at
        // radius r takes away 2 pi (r - c/3) c^2/2.
        Stock::Chamfer2 | Stock::Chamfer2V => {
            let (r, h, c, t) = (12., 20., 1.5, 2.);
            let (ri, hi, ci) = (r - t, h - t, c - t * (2. - SQRT_2));
            let post = |r: f64, h: f64, c: f64| PI * r * r * h - PI * (r - c / 3.) * c * c;
            let skin = |r: f64, h: f64, c: f64| {
                PI * (r - c) * (r - c) + PI * (2. * r - c) * c * SQRT_2 + 2. * PI * r * (h - c)
            };
            let ring = PI * (r * r - ri * ri);
            (
                post(r, h, c) - post(ri, hi, ci),
                skin(r, h, c) + ring + skin(ri, hi, ci),
            )
        }
        // A cylinder of radius 10 and height 24, its cavity of radius 8 and depth 22.
        Stock::Turn2 => {
            let v = PI * (100. * 24. - 64. * 22.);
            let area = PI * (100. + 2. * 10. * 24. + (100. - 64.) + 64. + 2. * 8. * 22.);
            (v, area)
        }
    }
}

#[test]
fn far_shells_keep_their_route_and_their_figures() {
    let mut wrong = Vec::new();
    let mut rows = 0;
    for stock in STOCKS {
        let (volume, area) = hand(stock);
        for x in PLACES {
            // The review's own places are for the boxes.
            if matches!(stock, Stock::Chamfer2 | Stock::Chamfer2V | Stock::Turn2) && matches!(x, 3.52e7 | 3.6e7)
            {
                continue;
            }
            rows += 1;
            let want = want(stock, x);
            let got = match MeshEngine::new().build_within(&part(stock, x), Duration::from_secs(120)) {
                Ok(mesh) if mesh.exact => {
                    // The figures' own rounding far out: a sum over the surface of
                    // coordinates near X, a few units in the last place of X times the area.
                    let doubt = 1e-6 + 4. * U * x.abs() * area;
                    if (mesh.volume - volume).abs() > doubt || (mesh.area - area).abs() > doubt {
                        wrong.push(format!(
                            "{stock:?} at {x:e}: exact, {} mm3 and {} mm2, by hand {volume} and {area} (doubt {doubt:e})",
                            mesh.volume, mesh.area
                        ));
                    }
                    Want::Exact
                }
                Ok(mesh) => match mesh.approximation_reason().map(reason_of) {
                    Some((why, at_size)) => match [NOT_VERIFIED, UNPROVED, TRIANGLE_CHECK, NO_OFFSET]
                        .into_iter()
                        .find(|w| *w == why)
                    {
                        Some(w) if at_size => {
                            // Cut at Size on the exact post: its shown figures hold the hand's.
                            let (v, a) = (mesh.shown_volume(0.), mesh.shown_area(0.));
                            if (v.value - volume).abs() > v.error || (a.value - area).abs() > a.error {
                                wrong.push(format!(
                                    "{stock:?} at {x:e}: shows {} +- {} mm3 and {} +- {} mm2, by hand {volume} and {area}",
                                    v.value, v.error, a.value, a.error
                                ));
                            }
                            Want::AtSize(w)
                        }
                        Some(w) => Want::Triangles(w),
                        None => {
                            wrong.push(format!(
                                "{stock:?} at {x:e}: triangles, {:?}",
                                mesh.approximation_reason()
                            ));
                            Want::Triangles("")
                        }
                    },
                    None => Want::Triangles(""),
                },
                Err(e) if e.message == NOT_CLOSED => Want::Refused(NOT_CLOSED),
                Err(e) => {
                    wrong.push(format!("{stock:?} at {x:e}: refused, {:?}", e.message));
                    Want::Refused("")
                }
            };
            if got != want {
                wrong.push(format!("{stock:?} at {x:e}: {got:?}, the table says {want:?}"));
            }
        }
    }
    assert_eq!(rows, 54);
    assert!(
        wrong.is_empty(),
        "{} of {rows} far rows wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Distance back to the three stock supports on the inside bevel,
/// including both its junctions. The leg shrinks to 0.3284 mm.
fn check_post_wall(mesh: &Mesh, x: f64, y: f64) {
    let mut low = f64::INFINITY;
    let mut high = 0f64;
    let mut ends = [false; 2];
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            let r = (p[0] - x).hypot(p[1] - y);
            let z = p[2];
            if r > 9.5 && r < 10.1 && z > 17.5 && z < 18.1 {
                let wall = (12. - r).min(20. - z).min((30.5 - r - z) / SQRT_2);
                low = low.min(wall);
                high = high.max(wall);
                ends[0] |= (r - 10.).abs() < 1e-6;
                ends[1] |= (z - 18.).abs() < 1e-6;
            }
        }
    }
    eprintln!("WALL\t{x}\t{y}\t{low}\t{high}\t{ends:?}");
    assert!(
        ends == [true; 2] && low >= 2. - 1e-6 && high <= 2. + 1e-6,
        "({x},{y}) bevel {ends:?}, wall {low}..{high}"
    );
}

#[test]
fn the_stored_bevel_net_keeps_the_far_posts_and_their_walls() {
    use Want::*;
    let (volume, area) = hand(Stock::Chamfer2);
    // The seven gains of review CQ's fourth read, its fourth witness,
    // and the two other directions through the distance refusal.
    let gains = [
        (250_000., 0.),
        (0., 200_000.),
        (0., 225_000.),
        (130_000., 130_000.),
    ];
    let places = [262_144., 262_160., 500_000., 3_500_000., 4e6, 2e7];
    let rows = gains
        .into_iter()
        .map(|(x, y)| (x, y, Exact))
        .chain(places.into_iter().flat_map(|p| {
            let along_y = match p {
                // The stored net exceeds what remains after charging the
                // parent. Before this proof the triangle check refused it.
                4e6 => AtSize(UNPROVED),
                2e7 => AtSize(NOT_VERIFIED),
                _ => Exact,
            };
            let along_x = match p {
                3_500_000. | 2e7 => AtSize(NOT_VERIFIED),
                _ => AtSize(UNPROVED),
            };
            let diagonal = if p == 2e7 {
                AtSize(NO_OFFSET)
            } else {
                AtSize(NOT_VERIFIED)
            };
            [(0., p, along_y), (p, 0., along_x), (p, p, diagonal)]
        }));
    for (x, y, expected) in rows {
        let m = MeshEngine::new()
            .build_within(&post_at(x, y), Duration::from_secs(120))
            .unwrap();
        if m.exact {
            assert_eq!(expected, Exact, "({x},{y})");
            let doubt = 1e-6 + 4. * U * x.hypot(y) * area;
            assert!(
                (m.volume - volume).abs() <= doubt && (m.area - area).abs() <= doubt,
                "({x},{y}) {} / {}",
                m.volume,
                m.area
            );
            check_post_wall(&m, x, y);
        } else {
            // On the triangle route, measure the roof and the open
            // bottom ring. Allow 0.02 mm on the polygonal rim.
            let mut cap = 0f64;
            let mut rim = f64::INFINITY;
            for (_, tri) in m.face_triangles() {
                for p in tri {
                    let r = (p[0] - x).hypot(p[1] - y);
                    if r < 9.65 && p[2] < 19. {
                        cap = cap.max(p[2]);
                    }
                    if p[2].abs() < 1e-6 {
                        rim = rim.min(r);
                    }
                }
            }
            eprintln!("TRIWALL\t{x}\t{y}\t{cap}\t{rim}");
            assert!(
                (20. - cap - 2.).abs() <= 1e-6 && (12. - rim - 2.).abs() <= 0.02,
                "({x},{y}) roof at {cap}, opening radius {rim}"
            );
            let AtSize(reason) = expected else {
                panic!("({x},{y}) lost exact: {:?}", m.approximation_reason())
            };
            assert_eq!(
                m.approximation_reason().map(reason_of),
                Some((reason, true)),
                "({x},{y})"
            );
            let (v, a) = (m.shown_volume(0.), m.shown_area(0.));
            assert!(
                (v.value - volume).abs() <= v.error && (a.value - area).abs() <= a.error,
                "({x},{y}) {v:?} / {a:?}"
            );
        }
    }
}
