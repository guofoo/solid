//! A Chamfer the exact kernel refuses at Size, on a run of tangent edges round a Fillet's arc
//! on leaning walls, is built in triangles on the kernel's own triangles of its stock
//! (decision N-630): every edge of the run is cut, as `main` cut them, and the volume is the
//! run cut at Size along each face, against a hand figure. The table is generated from the
//! lists below (stocks, runs, picks, sizes, places) and built of real documents.
//!
//! On `main` the kernel built each of these exact with a rolling ball of radius Size, whose
//! setback along each face is Size / tan(a/2): under Size where the faces meet at more than a
//! right angle (the Loft and the leaning Loft: `main` removed 22.0221 mm3 of the reviewer's
//! run where Size along each face removes 23.7205) and over it where they meet at less (the
//! tapered Loft).
use solid_engine::{rotation, FacePick, Mesh, MeshEngine, Outline, Plane, P3};
use solid_model::{Document, ItemId};
use std::{io::Write, sync::Arc, time::Duration};

const VARYING: &str =
    "The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.";

fn budget() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

fn built(d: &Document, id: ItemId) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(), budget())
}

#[derive(Clone, Copy, Debug)]
struct Place {
    name: &'static str,
    at: P3,
    turn: P3,
    k: f64,
}

impl Place {
    fn p(&self, q: P3) -> P3 {
        let v = rotation::apply(&rotation::matrix_of(self.turn), q.map(|x| x * self.k));
        [v[0] + self.at[0], v[1] + self.at[1], v[2] + self.at[2]]
    }
}

/// At the origin, far from it, and turned about all three axes at another scale.
const PLACES: [Place; 3] = [
    Place { name: "origin", at: [0.; 3], turn: [0.; 3], k: 1. },
    Place { name: "away", at: [1000., -700., 2500.], turn: [0.; 3], k: 1. },
    Place { name: "turned", at: [-300., 150., 40.], turn: [20., 35., -15.], k: 0.37 },
];

/// A Loft of two rectangles in planes y = 0 and y = h: the first `w0` x `d0` about the origin,
/// the second `w1` x `d1` about (`x1`, h, 0). Its walls: x = +-w/2 and z = +-d/2, leaning.
#[derive(Clone, Copy, Debug)]
struct Stock {
    name: &'static str,
    w0: f64,
    d0: f64,
    w1: f64,
    d1: f64,
    x1: f64,
    h: f64,
}

const LOFT: Stock = Stock { name: "Loft", w0: 16., d0: 8., w1: 30., d1: 15., x1: 0., h: 40. };
const LEAN: Stock = Stock { name: "Lean", w0: 16., d0: 8., w1: 16., d1: 8., x1: 10., h: 40. };
const TAPER: Stock = Stock { name: "Taper", w0: 20., d0: 10., w1: 12., d1: 6., x1: 0., h: 30. };
const BOX: Stock = Stock { name: "BoxLoft", w0: 30., d0: 15., w1: 30., d1: 15., x1: 0., h: 40. };

const RADIUS: f64 = 2.;

impl Stock {
    fn make(self, d: &mut Document, pl: &Place) -> ItemId {
        let mut rect = |y: f64, x: f64, w: f64, depth: f64| {
            let id = d.add_sketch_placed(Plane::Xz, pl.p([x, y, 0.]), pl.turn).unwrap();
            d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [w * pl.k, depth * pl.k] }).unwrap();
            id
        };
        let a = rect(0., 0., self.w0, self.d0);
        let b = rect(self.h, self.x1, self.w1, self.d1);
        d.loft(&[a, b]).unwrap()
    }
    /// The +X wall x = X0 + ax y, the -X wall x = -X0 + axm y, the +Z wall z = Z0 + bz y.
    fn walls(self) -> (f64, f64, f64, f64, f64, f64) {
        let (x0, z0) = (self.w0 / 2., self.d0 / 2.);
        let ax = (self.x1 + self.w1 / 2. - x0) / self.h;
        let axm = (self.x1 - self.w1 / 2. + x0) / self.h;
        let bz = (self.d1 / 2. - z0) / self.h;
        (x0, z0, self.h, ax, axm, bz)
    }
}

/// Which edge the Fillet rounds: the bottom +Z edge (the run on the +X wall: the lateral
/// +X+Z edge, the Fillet's arc, the bottom +X edge) or the lateral +X+Z edge (the run on the
/// bottom face: the bottom +X edge, the arc, the bottom +Z edge).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fillet {
    Bottom,
    Lateral,
}

type V = [f64; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, s: f64) -> V { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V) -> V { mul(a, 1. / dot(a, a).sqrt()) }

/// A piece of a run: its point and the other face's normal at a parameter in [0, 1].
type Piece = Box<dyn Fn(f64) -> (V, V)>;

/// A run in local millimetres (k = 1): the face every piece lies on (its outward normal), the
/// three pieces in order, the planes the run ends on (their normals; the run's two end points
/// lie on them) and a point near the middle of each piece, for its pick.
struct Run {
    face: V,
    pieces: Vec<(&'static str, Piece)>,
    ends: [V; 2],
}

fn run(stock: Stock, fillet: Fillet) -> Run {
    let (x0, z0, h, ax, axm, bz) = stock.walls();
    let n_x = unit([1., -ax, 0.]);
    let n_z = unit([0., -bz, 1.]);
    let r = RADIUS;
    match fillet {
        Fillet::Bottom => {
            // The Fillet's axis runs along x at y = r; in the plane x = const it is a circle of
            // radius r tangent to the bottom (y = 0) and to the +Z wall.
            let zc = z0 + bz * r - r * (1. + bz * bz).sqrt();
            let top_phi = 1f64.atan2(bz);
            let arc = move |t: f64| {
                let phi = top_phi * (1. - t);
                let y = r - r * phi.cos();
                ([x0 + ax * y, y, zc + r * phi.sin()], [0., -phi.cos(), phi.sin()])
            };
            let tangent = arc(0.).0;
            let top = [x0 + ax * h, h, z0 + bz * h];
            let (b0, b1) = ([x0, 0., zc], [x0, 0., -z0]);
            Run {
                face: n_x,
                pieces: vec![
                    ("lateral", Box::new(move |t| (add(top, mul(sub(tangent, top), t)), n_z))),
                    ("arc", Box::new(arc)),
                    ("bottomX", Box::new(move |t| (add(b0, mul(sub(b1, b0), t)), [0., -1., 0.]))),
                ],
                // The top face, and the -Z wall z = -z0 - bz y.
                ends: [[0., 1., 0.], [0., bz, 1.]],
            }
        }
        Fillet::Lateral => {
            // The Fillet's axis runs along the lateral edge, at r from both walls.
            let along = [ax, 1., bz];
            let interior = std::f64::consts::PI - dot(n_x, n_z).acos();
            let inward = unit(mul(add(n_x, n_z), -1.));
            let c0 = add([x0, 0., z0], mul(inward, r / (interior / 2.).sin()));
            let turn = dot(n_x, n_z).acos();
            let across = unit(sub(n_z, mul(n_x, dot(n_x, n_z))));
            let arc = move |t: f64| {
                let n = add(mul(n_x, (turn * t).cos()), mul(across, (turn * t).sin()));
                let s = -(c0[1] + r * n[1]) / along[1];
                (add(add(c0, mul(along, s)), mul(n, r)), n)
            };
            let (a0, a1) = (arc(0.).0, arc(1.).0);
            let (e0, e1) = ([x0, 0., -z0], [-x0, 0., z0]);
            Run {
                face: [0., -1., 0.],
                pieces: vec![
                    ("bottomX", Box::new(move |t| (add(e0, mul(sub(a0, e0), t)), n_x))),
                    ("arc", Box::new(arc)),
                    ("bottomZ", Box::new(move |t| (add(a1, mul(sub(e1, a1), t)), n_z))),
                ],
                // The -Z wall z = -z0 - bz y, and the -X wall x = -x0 + axm y.
                ends: [[0., bz, 1.], [1., -axm, 0.]],
            }
        }
    }
}

/// The bevel's cross-section normal to the edge at `p` (edge direction `e`): Size `d` along
/// each face, between the edge and the two rails. Its area and its centroid from `p`.
fn section(e: V, n1: V, n2: V, d: f64) -> (f64, V) {
    let mut t1 = unit(cross(n1, e));
    if dot(t1, n2) > 0. { t1 = mul(t1, -1.); }
    let mut t2 = unit(cross(n2, e));
    if dot(t2, n1) > 0. { t2 = mul(t2, -1.); }
    let alpha = dot(t1, t2).clamp(-1., 1.).acos();
    (0.5 * d * d * alpha.sin(), mul(add(t1, t2), d / 3.))
}

/// What the run cut whole at Size `d` along each face removes (mm3, k = 1). A section that
/// stays in the edge's normal plane sweeps dV = A (1 - kappa c . N) ds on a plane curve
/// (kappa N its curvature vector, c the section's centroid from the edge); where the run
/// ends on a face that is not normal to it, the bevel runs on to that face: A s(c), with
/// s(c) = -(c . m) / (e . m) the centroid's run along the edge to the end plane of normal m.
/// Simpson's rule on 400 intervals a piece. Each face is taken flat across the bevel (the
/// Fillet's tangent plane on the arc), as the triangle tool cuts it.
fn hand(run: &Run, d: f64) -> f64 {
    const N: usize = 400;
    let h = 1e-5;
    let mut total = 0.;
    for (_, piece) in &run.pieces {
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let w = if i == 0 || i == N { 1. } else if i % 2 == 1 { 4. } else { 2. } / (3. * N as f64);
            let (tm, tp) = ((t - h).max(0.), (t + h).min(1.));
            let (pm, pp) = (piece(tm).0, piece(tp).0);
            let d1 = mul(sub(pp, pm), 1. / (tp - tm));
            // The second difference about the middle of the three (one-sided at the ends,
            // where a line has none and the arc's is the same to first order).
            let mid = piece((tm + tp) / 2.).0;
            let d2 = mul(add(sub(pp, mul(mid, 2.)), pm), 4. / ((tp - tm) * (tp - tm)));
            let speed = dot(d1, d1).sqrt();
            let e = mul(d1, 1. / speed);
            let kappa = mul(sub(d2, mul(e, dot(d2, e))), 1. / (speed * speed));
            let (area, c) = section(e, run.face, piece(t).1, d);
            total += w * speed * area * (1. - dot(kappa, c));
        }
    }
    for (end, m) in [(0usize, run.ends[0]), (1, run.ends[1])] {
        let piece = &run.pieces[if end == 0 { 0 } else { run.pieces.len() - 1 }].1;
        let (t0, t1) = if end == 0 { (0., 1e-6) } else { (1. - 1e-6, 1.) };
        let e = unit(sub(piece(t1).0, piece(t0).0));
        let (area, c) = section(e, run.face, piece(if end == 0 { 0. } else { 1. }).1, d);
        let s = -dot(c, m) / dot(e, m);
        total += if end == 0 { -area * s } else { area * s };
    }
    total
}

/// Squared distance from `p` to the triangle `abc` (Ericson, Real-Time Collision Detection 5.1.5).
fn to_triangle2(p: P3, a: P3, b: P3, c: P3) -> f64 {
    let at = |o: P3, d: P3, t: f64| add(o, mul(d, t));
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    let q = if d1 <= 0. && d2 <= 0. { a } else {
        let bp = sub(p, b);
        let (d3, d4) = (dot(ab, bp), dot(ac, bp));
        if d3 >= 0. && d4 <= d3 { b } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0. && d1 >= 0. && d3 <= 0. { at(a, ab, d1 / (d1 - d3)) } else {
                let cp = sub(p, c);
                let (d5, d6) = (dot(ab, cp), dot(ac, cp));
                if d6 >= 0. && d5 <= d6 { c } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0. && d2 >= 0. && d6 <= 0. { at(a, ac, d2 / (d2 - d6)) } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. { at(b, sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))) } else {
                            let den = 1. / (va + vb + vc);
                            add(a, add(mul(ab, vb * den), mul(ac, vc * den)))
                        }
                    }
                }
            }
        }
    };
    let gap = sub(q, p);
    dot(gap, gap)
}

/// How many of the stock edge's own points (nine along each of its segments, in the placed
/// coordinates, farther than 0.3 Size from its two ends) the result still has on its surface
/// (within 0.1 Size), and how many there are: a cut edge keeps none.
fn uncut(stock: &Mesh, edge: u32, result: &Mesh, size: f64) -> (usize, usize) {
    let mut points = vec![];
    for (s, _) in stock.edges.iter().zip(&stock.edge_of).filter(|(_, &id)| id == edge) {
        let [a, b] = s.map(|p| p.map(f64::from));
        points.extend((0..=8).map(|i| add(a, mul(sub(b, a), i as f64 / 8.))));
    }
    let far = |a: P3, b: P3| dot(sub(a, b), sub(a, b)).sqrt();
    let mut ends = (points[0], points[0], -1.);
    for a in &points { for b in &points { if far(*a, *b) > ends.2 { ends = (*a, *b, far(*a, *b)); } } }
    let margin = (0.3 * size).min(0.45 * ends.2);
    let samples: Vec<P3> = points.into_iter().filter(|p| far(*p, ends.0) >= margin && far(*p, ends.1) >= margin).collect();
    let triangles: Vec<[P3; 3]> = result.face_triangles().map(|(_, t)| t).collect();
    let near = (0.1 * size).powi(2);
    let kept = samples.iter().filter(|p| triangles.iter().any(|t| to_triangle2(**p, t[0], t[1], t[2]) <= near)).count();
    (kept, samples.len())
}

/// Whether a Hole follows the Chamfer (a through hole of diameter 5 down from the top face, at
/// its middle: clear of the run's bevel).
#[derive(Clone, Copy, Debug, PartialEq)]
enum After {
    Nothing,
    Hole,
}

/// One row: the stock and its Fillet, the run's pieces picked (by the middle of each stock
/// edge), Size, the place; what is built against what the run cut at Size removes.
fn row(stock: Stock, fillet: Fillet, picks: &[usize], size: f64, pl: &Place, after: After, exact: bool, bad: &mut Vec<String>) {
    let run = run(stock, fillet);
    let names: Vec<&str> = picks.iter().map(|&i| run.pieces[i].0).collect();
    let label = format!("{}.{fillet:?} picks={} size={size} {} after={after:?}", stock.name, names.join("+"), pl.name);
    println!("BEGIN {label}");
    std::io::stdout().flush().unwrap();
    let mut d = Document::new();
    let loft = stock.make(&mut d, pl);
    // The Fillet's edge, by a point of it: the bottom +Z edge at x = 0, or the lateral edge
    // half-way up.
    let fillet_pick = match fillet {
        Fillet::Bottom => [0., 0., stock.d0 / 2.],
        Fillet::Lateral => {
            let (x0, z0, h, ax, _, bz) = stock.walls();
            [x0 + ax * h / 2., h / 2., z0 + bz * h / 2.]
        }
    };
    let body = d.fillet(loft, RADIUS * pl.k, vec![pl.p(fillet_pick)]).unwrap();
    let top = FacePick { point: pl.p([stock.x1, stock.h, 0.]), normal: rotation::apply(&rotation::matrix_of(pl.turn), [0., 1., 0.]) };
    // What the run is cut from: the filleted stock, with the Hole when one follows (it does not
    // reach the run), both exact.
    let mut whole = Document::from_json(&d.to_json()).unwrap();
    let whole_id = match after { After::Hole => whole.hole(body, 5. * pl.k, None, top).unwrap(), After::Nothing => body };
    let (Ok(stock_mesh), Ok(whole_mesh)) = (built(&d, body), built(&whole, whole_id)) else {
        bad.push(format!("{label}: the stock did not build"));
        return;
    };
    assert!(stock_mesh.exact && whole_mesh.exact, "{label}: the stock is exact on both trees");
    let edges: Vec<u32> = run.pieces.iter().map(|(name, piece)| {
        stock_mesh.edge_at(pl.p(piece(0.5).0)).unwrap_or_else(|| panic!("{label}: no stock edge {name}"))
    }).collect();
    let points: Vec<P3> = picks.iter().map(|&i| stock_mesh.edge(edges[i]).unwrap().middle).collect();
    let s = size * pl.k;
    let mut id = d.chamfer(body, s, points).unwrap();
    if after == After::Hole {
        id = d.hole(id, 5. * pl.k, None, top).unwrap();
    }
    let k3 = pl.k.powi(3);
    let removed = hand(&run, size) * k3;
    let truth = whole_mesh.volume - removed;
    match built(&d, id) {
        Err(e) => bad.push(format!("{label}: failed ({}) where main builds", e.message)),
        Ok(m) => {
            let shown = m.shown_volume(0.);
            let cut: Vec<(usize, usize)> = edges.iter().map(|&e| uncut(&stock_mesh, e, &m, s)).collect();
            println!(
                "ROW {label} | exact={} uncut={cut:?} shown={:.6}+-{:.6} truth={truth:.6} hand={:.6} reason={:?}",
                m.exact, shown.value, shown.error, removed / k3, m.approximation_reason()
            );
            if m.exact != exact {
                bad.push(format!("{label}: exact = {} ({:?})", m.exact, m.approximation_reason()));
            }
            if !exact && m.approximation_reason() != Some(VARYING) {
                bad.push(format!("{label}: reason {:?}", m.approximation_reason()));
            }
            for ((name, _), (kept, of)) in run.pieces.iter().zip(&cut) {
                if *kept != 0 || *of == 0 {
                    bad.push(format!("{label}: {name} keeps {kept} of its {of} points: not cut along its length"));
                }
            }
            // The run cut whole at Size: inside 6% of the hand figure (an edge of the run left
            // uncut takes 18% or more off it), and the truth inside what the window says.
            let off = (whole_mesh.volume - shown.value) - removed;
            let tolerance = if exact { 1e-3 * k3 } else { 0.06 * removed };
            if off.abs() > tolerance {
                bad.push(format!("{label}: removes {:.6} where the run cut at Size removes {:.6} (k^3 = {k3})", whole_mesh.volume - shown.value, removed));
            }
            if (shown.value - truth).abs() > shown.error + 1e-6 * k3 {
                bad.push(format!("{label}: shows {:.6} +- {:.6}, the truth {truth:.6} outside", shown.value, shown.error));
            }
        }
    }
}

/// Each piece alone and all three together.
const PICKS: [&[usize]; 4] = [&[0], &[1], &[2], &[0, 1, 2]];

fn table(stocks: &[Stock], exact: bool) {
    let mut bad = vec![];
    for &stock in stocks {
        for fillet in [Fillet::Bottom, Fillet::Lateral] {
            for pl in &PLACES {
                for picks in PICKS {
                    for size in [1., 1.8] {
                        row(stock, fillet, picks, size, pl, After::Nothing, exact, &mut bad);
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} bad rows\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn loft_runs_round_a_fillet_are_cut_whole_at_size() {
    table(&[LOFT], false);
}

#[test]
fn leaning_loft_runs_round_a_fillet_are_cut_whole_at_size() {
    table(&[LEAN], false);
}

#[test]
fn tapered_loft_runs_round_a_fillet_are_cut_whole_at_size() {
    table(&[TAPER], false);
}

/// Square walls: the angle stays 90 degrees round the arc, so the kernel builds the run exact,
/// at Size, on both trees.
#[test]
fn square_runs_stay_exact_at_size() {
    table(&[BOX], true);
}

/// The reviewer's four rows (the Loft, the Fillet on its bottom +Z edge, Size 1, at the
/// origin) and a Hole after the Chamfer, which drops the triangles' normals the window reads
/// the volume by.
#[test]
fn the_reviewers_rows_and_a_hole_after() {
    let mut bad = vec![];
    for picks in [&[1usize][..], &[0, 1, 2], &[2], &[0]] {
        row(LOFT, Fillet::Bottom, picks, 1., &PLACES[0], After::Nothing, false, &mut bad);
    }
    for pl in &PLACES {
        for picks in [&[1usize][..], &[0, 1, 2]] {
            row(LOFT, Fillet::Bottom, picks, 1., pl, After::Hole, false, &mut bad);
        }
    }
    assert!(bad.is_empty(), "{} bad rows\n{}", bad.len(), bad.join("\n"));
}

/// The hand figure itself: on square walls (every angle 90 degrees) the run cut at Size is
/// the line pieces' right prisms and the arc's ring, by elementary figures.
#[test]
fn the_hand_figure_on_square_walls_is_elementary() {
    for size in [1., 1.8] {
        let a = size * size / 2.;
        // Bottom: the lateral piece from y = 40 down to y = 2 (38), the bottom piece from
        // z = 7.5 - 2 down to -7.5 (13), the quarter ring of radius 2 with the bevel's
        // centroid at size / 3 inside it.
        let bottom = a * (38. + 13.) + a * (RADIUS - size / 3.) * std::f64::consts::FRAC_PI_2;
        // Lateral: the bottom +X piece from z = -7.5 to 7.5 - 2 (13), the bottom +Z piece from
        // x = 15 - 2 to -15 (28), the quarter ring.
        let lateral = a * (13. + 28.) + a * (RADIUS - size / 3.) * std::f64::consts::FRAC_PI_2;
        for (fillet, expected) in [(Fillet::Bottom, bottom), (Fillet::Lateral, lateral)] {
            let got = hand(&run(BOX, fillet), size);
            assert!((got - expected).abs() < 1e-6, "{fillet:?} size {size}: {got} vs {expected}");
        }
    }
}
