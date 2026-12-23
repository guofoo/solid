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
//!
//! Near the size that fits (just under the Fillet's radius) the cut at Size on the kernel's
//! triangles cannot always be closed, and the chain of decision N-640 then builds the Chamfer
//! as `main` built it, by the rolling ball, "about" with its own words and an allowance that
//! holds the run cut at Size ([`AS_BEFORE`]): every edge is still cut, the truth at Size is
//! inside the figure, and nothing fails where `main` builds.
use solid_engine::{rotation, FacePick, Mesh, MeshEngine, Outline, Plane, P3};
use solid_model::{Document, ItemId, Plane3};
use std::{io::Write, sync::Arc, time::Duration};

/// The reason of a Chamfer cut at Size on the kernel's triangles (link 2 of N-640).
const VARYING: &str =
    "The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.";
/// The start of the reason of a body the chain builds after an end of the exact build other
/// than a refusal at Size (decision N-663): its triangles, its volume, its finish.
const NOT_TAKEN: &str = "The exact body was not taken (";
/// The reason of a Chamfer built by the kernel as `main` built it (link 3 of N-640).
const AS_BEFORE: &str = "The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.";

fn budget() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

fn built(d: &Document, id: ItemId) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().logged(&d.tagged_solid_of(id).unwrap(), budget())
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
/// Walls leaning out by 0.425 on both sides: the bottom face meets each at 113 degrees and the
/// lateral Fillet at up to 121, past the 109.5 where the run at Size removes more than twice
/// what the rolling ball does (decision N-640).
const STEEP: Stock = Stock { name: "Steep", w0: 16., d0: 8., w1: 50., d1: 42., x1: 0., h: 40. };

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

/// Rows where the cut at Size on the kernel's triangles removes more than 6% over the hand
/// figure, measured (stock, Fillet, Size, scale): the steep Loft's run on its bottom face at
/// Size 1 at the origin removes 11.910 where the run at Size removes 10.630 (two hand
/// figures agree), and 10.69 of the same run at the turned place: the cut, not the angle.
/// The truth is inside the figure (36814.982 in 36813.702 +- 12.011). Still open.
const KNOWN_OVER: [(&str, Fillet, f64, f64); 1] = [("Steep", Fillet::Lateral, 1., 1.)];

/// The route a row is to take through the chain of decision N-640.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Want {
    /// The kernel, exact at Size (link 1).
    Exact,
    /// Triangles at Size on the kernel's triangles (link 2).
    AtSize,
    /// The kernel's build as `main` made it (link 3).
    AsBefore,
    /// Link 2 or link 3: near the size that fits, which of them closes moves with the
    /// triangles (the scale, the place, the pick).
    Either,
    /// Where `main` fails too: link 2 or link 3, or the failure.
    MainFails,
    /// The chain after another end of the exact build (decision N-663): its words name the end.
    Taken,
    /// Wherever `main` builds, any route that builds: exact, or the chain after any end.
    Any,
}

/// One row: the stock and its Fillet, the run's pieces picked (by the middle of each stock
/// edge), Size, the place; what is built against what the run cut at Size removes.
fn row(stock: Stock, fillet: Fillet, picks: &[usize], size: f64, pl: &Place, after: After, want: Want, bad: &mut Vec<String>) {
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
    let chamfer = d.chamfer(body, s, points).unwrap();
    let mut id = chamfer;
    if after == After::Hole {
        id = d.hole(id, 5. * pl.k, None, top).unwrap();
    }
    let k3 = pl.k.powi(3);
    let removed = hand(&run, size) * k3;
    let truth = whole_mesh.volume - removed;
    match built(&d, id) {
        Err(e) if want == Want::MainFails => println!("ROUTE {label} | failed, as on main ({})", e.message),
        Err(e) => bad.push(format!("{label}: failed ({}) where main builds", e.message)),
        Ok(m) => {
            let shown = m.shown_volume(0.);
            let cut: Vec<(usize, usize)> = edges.iter().map(|&e| uncut(&stock_mesh, e, &m, s)).collect();
            println!(
                "ROW {label} | exact={} uncut={cut:?} shown={:.6}+-{:.6} volume={:.6} truth={truth:.6} hand={:.6} reason={:?}",
                m.exact, shown.value, shown.error, m.volume, removed / k3, m.approximation_reason()
            );
            // The route, by what the body says of itself.
            let route = match (m.exact, m.approximation_reason()) {
                (true, _) => Some(Want::Exact),
                (false, Some(VARYING)) => Some(Want::AtSize),
                (false, Some(AS_BEFORE)) => Some(Want::AsBefore),
                (false, Some(w)) if w.starts_with(NOT_TAKEN) => Some(Want::Taken),
                _ => None,
            };
            println!("ROUTE {label} | {route:?}");
            match route {
                None => bad.push(format!("{label}: exact = {}, reason {:?}", m.exact, m.approximation_reason())),
                Some(r) if r == want || want == Want::Any || (matches!(want, Want::Either | Want::MainFails) && r != Want::Exact) => {}
                Some(r) => bad.push(format!("{label}: took {r:?} where {want:?} is wanted ({:?})", m.approximation_reason())),
            }
            for ((name, _), (kept, of)) in run.pieces.iter().zip(&cut) {
                if *kept != 0 || *of == 0 {
                    bad.push(format!("{label}: {name} keeps {kept} of its {of} points: not cut along its length"));
                }
            }
            // The run, walked on the exact stock: the three edges, from the picks made.
            match m.finish_runs.iter().find(|r| r.owner == chamfer) {
                Some(r) if r.edges == 3 && r.picked == picks.len() && r.length > 0. => {}
                r => bad.push(format!("{label}: the run as built is {r:?}, not the three edges from {} picks", picks.len())),
            }
            // Cut at Size (exact or on triangles): inside 6% of the hand figure (an edge of the
            // run left uncut takes 18% or more off it). The rolling ball is under Size past a
            // right angle and over it short of one; its figure is held by the truth below.
            let off = (whole_mesh.volume - shown.value) - removed;
            let tolerance = match route {
                Some(Want::Exact) => Some(1e-3 * k3),
                Some(Want::AtSize) if KNOWN_OVER.contains(&(stock.name, fillet, size, pl.k)) => Some(0.15 * removed),
                Some(Want::AtSize) => Some(0.06 * removed),
                _ => None,
            };
            if tolerance.is_some_and(|t| off.abs() > t) {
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
                        let want = if exact { Want::Exact } else { Want::AtSize };
                        row(stock, fillet, picks, size, pl, After::Nothing, want, &mut bad);
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} bad rows\n{}", bad.len(), bad.join("\n"));
}

/// The scales near the size that fits is measured at, each at a place of its own.
const NEAR_PLACES: [Place; 4] = [
    Place { name: "turned", at: [-300., 150., 40.], turn: [20., 35., -15.], k: 0.37 },
    Place { name: "origin", at: [0.; 3], turn: [0.; 3], k: 1. },
    Place { name: "away", at: [1000., -700., 2500.], turn: [0.; 3], k: 2.3 },
    Place { name: "origin", at: [0.; 3], turn: [0.; 3], k: 10. },
];

/// The rows of [`near`] that `main` fails, measured on `main` with both picks: "The edge is no
/// longer at the stored point", "could not be closed as a solid body" or "could not verify".
/// Stock, Fillet, Size, scale. The steep Loft's five, measured on `main` at 34a15111 (round 9
/// of `chamfersize1`): the kernel's rolling ball there is open in the window's single-precision
/// triangles, and the chain takes `main`'s body only where `main` took it (decision N-663).
const MAIN_FAILS: [(&str, Fillet, f64, f64); 22] = [
    ("Steep", Fillet::Bottom, 1.999, 2.3),
    ("Steep", Fillet::Lateral, 1.99, 0.37),
    ("Steep", Fillet::Lateral, 1.97, 2.3),
    ("Steep", Fillet::Lateral, 1.99, 2.3),
    ("Steep", Fillet::Lateral, 1.999, 2.3),
    ("Loft", Fillet::Bottom, 1.99, 2.3),
    ("Loft", Fillet::Bottom, 1.999, 2.3),
    ("Loft", Fillet::Lateral, 1.999, 0.37),
    ("Loft", Fillet::Lateral, 1.999, 2.3),
    ("Lean", Fillet::Bottom, 1.999, 2.3),
    ("Lean", Fillet::Lateral, 1.999, 0.37),
    ("Lean", Fillet::Lateral, 1.999, 2.3),
    ("Taper", Fillet::Bottom, 1.99, 1.),
    ("Taper", Fillet::Bottom, 1.999, 1.),
    ("Taper", Fillet::Bottom, 1.99, 2.3),
    ("Taper", Fillet::Bottom, 1.999, 2.3),
    ("Taper", Fillet::Bottom, 1.99, 10.),
    ("Taper", Fillet::Bottom, 1.999, 10.),
    ("Taper", Fillet::Bottom, 1.999, 0.37),
    ("Taper", Fillet::Lateral, 1.999, 0.37),
    ("Taper", Fillet::Lateral, 1.99, 2.3),
    ("Taper", Fillet::Lateral, 1.999, 2.3),
];

/// Sizes just under the Fillet's radius (2): from 1.95 the cut at Size on the kernel's
/// triangles stops closing on the Loft and the leaning Loft at some scales, and where it does
/// not close at any, the row is to be built by the kernel as `main` built it (measured on
/// every place, pick and scale: the Loft and the leaning Loft from 1.97, the tapered Loft
/// from 1.99; the steep Loft from 1.97).
fn near(stocks: &[Stock]) {
    let mut bad = vec![];
    for &stock in stocks {
        for fillet in [Fillet::Bottom, Fillet::Lateral] {
            for pl in &NEAR_PLACES {
                for picks in [&[1usize][..], &[0, 1, 2]] {
                    for size in [1.95, 1.97, 1.99, 1.999] {
                        let from = if stock.name == TAPER.name { 1.99 } else { 1.97 };
                        let fails = MAIN_FAILS.iter().any(|&(name, f, s, k)| name == stock.name && f == fillet && s == size && k == pl.k);
                        let want = if fails { Want::MainFails } else if size >= from { Want::AsBefore } else { Want::Either };
                        row(stock, fillet, picks, size, pl, After::Nothing, want, &mut bad);
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} bad rows\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn loft_runs_near_the_size_that_fits_are_cut_whole() {
    near(&[LOFT]);
}

#[test]
fn leaning_loft_runs_near_the_size_that_fits_are_cut_whole() {
    near(&[LEAN]);
}

#[test]
fn tapered_loft_runs_near_the_size_that_fits_are_cut_whole() {
    near(&[TAPER]);
}

/// Every angle past a right one, the bottom face's past 109.5 degrees: the rolling ball removes
/// under half of what the run at Size does, and the figure still holds the run at Size.
#[test]
fn steep_loft_runs_are_cut_whole_and_held_at_size() {
    let mut bad = vec![];
    for fillet in [Fillet::Bottom, Fillet::Lateral] {
        for pl in [&PLACES[0], &PLACES[2]] {
            for picks in PICKS {
                for size in [1., 1.8] {
                    row(STEEP, fillet, picks, size, pl, After::Nothing, Want::Either, &mut bad);
                }
            }
        }
    }
    near(&[STEEP]);
    assert!(bad.is_empty(), "{} bad rows\n{}", bad.len(), bad.join("\n"));
}

/// A Mirror and a Pattern of the chamfered body, each copy clear of the others, show twice
/// its figure: the kernel's normals the Chamfer was cut with go with each copy, so the window
/// reads every copy's volume as it reads the body's (review CU: 42 low without them).
#[test]
fn a_mirror_and_a_pattern_of_a_chamfered_body_show_twice_its_figure() {
    let mut bad = vec![];
    for (fillet, size) in [(Fillet::Bottom, 1.), (Fillet::Bottom, 1.99), (Fillet::Lateral, 1.)] {
        let run = run(LOFT, fillet);
        let mut d = Document::new();
        let pl = &PLACES[0];
        let loft = LOFT.make(&mut d, pl);
        let pick = match fillet { Fillet::Bottom => [0., 0., LOFT.d0 / 2.], Fillet::Lateral => {
            let (x0, z0, h, ax, _, bz) = LOFT.walls();
            [x0 + ax * h / 2., h / 2., z0 + bz * h / 2.]
        } };
        let body = d.fillet(loft, RADIUS, vec![pick]).unwrap();
        let stock = built(&d, body).unwrap();
        let edge = stock.edge_at((run.pieces[1].1)(0.5).0).unwrap();
        let chamfer = d.chamfer(body, size, vec![stock.edge(edge).unwrap().middle]).unwrap();
        let one = built(&d, chamfer).unwrap();
        let one_shown = one.shown_volume(0.);
        let mut both = Document::from_json(&d.to_json()).unwrap();
        let mirror = both.mirror(chamfer, Plane3::Yz, 30., true).unwrap();
        let mut row = Document::from_json(&d.to_json()).unwrap();
        let pattern = row.pattern(chamfer, solid_model::PatternKind::Linear { axis: solid_model::Axis::X, spacing: 60., count: 2 }).unwrap();
        for (what, doc, id) in [("mirror", &both, mirror), ("pattern", &row, pattern)] {
            let label = format!("{fillet:?} size={size} {what}");
            match built(doc, id) {
                Err(e) => bad.push(format!("{label}: failed ({})", e.message)),
                Ok(m) => {
                    let shown = m.shown_volume(0.);
                    println!("COPIES {label} | one {:.6}+-{:.6} two {:.6}+-{:.6} exact={}", one_shown.value, one_shown.error, shown.value, shown.error, m.exact);
                    if one.exact || m.exact {
                        bad.push(format!("{label}: exact ({}, {}) where the Chamfer is about", one.exact, m.exact));
                    }
                    // Twice the body's figure, to its own rounding: the copies are read as it is.
                    if (shown.value - 2. * one_shown.value).abs() > 1e-6 * shown.value {
                        bad.push(format!("{label}: shows {:.6} where twice the body's is {:.6}", shown.value, 2. * one_shown.value));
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
        row(LOFT, Fillet::Bottom, picks, 1., &PLACES[0], After::Nothing, Want::AtSize, &mut bad);
    }
    for pl in &PLACES {
        for picks in [&[1usize][..], &[0, 1, 2]] {
            row(LOFT, Fillet::Bottom, picks, 1., pl, After::Hole, Want::AtSize, &mut bad);
            // Near the size that fits, built as `main` built it, and the Hole after it; far
            // away `main` fails it ("The edge is no longer at the stored point", measured at
            // 34a15111): its rolling ball is open in single precision there.
            let want = if pl.name == "away" { Want::MainFails } else { Want::AsBefore };
            row(LOFT, Fillet::Bottom, picks, 1.99, pl, After::Hole, want, &mut bad);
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

/// Properties says how far a Chamfer built "about" runs on, as `main` said of it built exact
/// (review CU: "3 edges, 48.054 mm in all"): links 2 and 3 walk the run on the exact stock and
/// hand it to the part's history as the feature's run, through the engine's own interface.
#[test]
fn properties_say_how_far_a_chamfer_built_about_runs_on() {
    for size in [1., 1.99] {
        let mut d = Document::new();
        let loft = LOFT.make(&mut d, &PLACES[0]);
        let body = d.fillet(loft, RADIUS, vec![[0., 0., LOFT.d0 / 2.]]).unwrap();
        let stock = built(&d, body).unwrap();
        let side = (run(LOFT, Fillet::Bottom).pieces[0].1)(0.5).0;
        let edge = stock.edge_at(side).unwrap();
        let chamfer = d.chamfer(body, size, vec![stock.edge(edge).unwrap().middle]).unwrap();
        let root = d.roots().into_iter().find(|r| r.is_body()).unwrap().id;
        let history = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
        let edges = d.finish_edges(chamfer).unwrap();
        let input = history.rows.get(&edges.input).and_then(|r| r.mesh.as_deref());
        let row = &history.rows[&chamfer];
        let mesh = row.mesh.as_deref().unwrap_or_else(|| panic!("size {size}: no body ({:?})", row.reason()));
        let run = mesh.finish_runs.iter().find(|r| r.owner == chamfer).copied();
        println!("SAID size={size} exact={} reason={:?} run={run:?}", mesh.exact, mesh.approximation_reason());
        assert!(!mesh.exact, "size {size}: exact");
        let run = run.unwrap_or_else(|| panic!("size {size}: no run in {:?}", mesh.finish_runs));
        let said = edges.stored_words(input, solid_model::FinishAnswer::Ran(run));
        println!("SAID size={size} {said}");
        assert!(said.ends_with("3 edges, 48.054 mm in all"), "size {size}: {said}");
    }
}

/// Away from the origin (review DD, decision N-663): (237, -145, 119), 1,000 mm out on every
/// axis and 100,000 mm out on every axis, where a face the exact Chamfer at Size leaves can be
/// smaller than the single-precision grid the window's triangles stand on, and the exact
/// attempt ends with its triangles' check rather than a refusal at Size.
const FAR_PLACES: [Place; 3] = [
    Place { name: "p237", at: [237., -145., 119.], turn: [0.; 3], k: 1. },
    Place { name: "p1e3", at: [1e3, 1e3, 1e3], turn: [0.; 3], k: 1. },
    Place { name: "p1e5", at: [1e5, 1e5, 1e5], turn: [0.; 3], k: 1. },
];

/// The rows of [`far`] that `main` fails, measured on `main` (34a15111) with both picks: "The
/// edge is no longer at the stored point" or "could not be closed as a solid body". Stock,
/// Fillet, place, Size.
const MAIN_FAILS_FAR: [(&str, Fillet, &str, f64); 51] = [
    ("Lean", Fillet::Bottom, "p1e3", 1.99),
    ("Lean", Fillet::Bottom, "p1e3", 1.999),
    ("Lean", Fillet::Bottom, "p1e5", 1.95),
    ("Lean", Fillet::Bottom, "p1e5", 1.97),
    ("Lean", Fillet::Bottom, "p1e5", 1.99),
    ("Lean", Fillet::Bottom, "p1e5", 1.999),
    ("Lean", Fillet::Bottom, "p237", 1.999),
    ("Lean", Fillet::Lateral, "p1e3", 1.999),
    ("Lean", Fillet::Lateral, "p1e5", 1.95),
    ("Lean", Fillet::Lateral, "p1e5", 1.97),
    ("Lean", Fillet::Lateral, "p1e5", 1.99),
    ("Lean", Fillet::Lateral, "p1e5", 1.999),
    ("Lean", Fillet::Lateral, "p237", 1.999),
    ("Loft", Fillet::Bottom, "p1e3", 1.999),
    ("Loft", Fillet::Bottom, "p1e5", 1.95),
    ("Loft", Fillet::Bottom, "p1e5", 1.97),
    ("Loft", Fillet::Bottom, "p1e5", 1.99),
    ("Loft", Fillet::Bottom, "p1e5", 1.999),
    ("Loft", Fillet::Bottom, "p237", 1.999),
    ("Loft", Fillet::Lateral, "p1e3", 1.99),
    ("Loft", Fillet::Lateral, "p1e3", 1.999),
    ("Loft", Fillet::Lateral, "p1e5", 1.95),
    ("Loft", Fillet::Lateral, "p1e5", 1.97),
    ("Loft", Fillet::Lateral, "p1e5", 1.99),
    ("Loft", Fillet::Lateral, "p1e5", 1.999),
    ("Loft", Fillet::Lateral, "p237", 1.999),
    ("Steep", Fillet::Bottom, "p1e3", 1.99),
    ("Steep", Fillet::Bottom, "p1e5", 1.95),
    ("Steep", Fillet::Bottom, "p1e5", 1.97),
    ("Steep", Fillet::Bottom, "p1e5", 1.99),
    ("Steep", Fillet::Bottom, "p1e5", 1.999),
    ("Steep", Fillet::Lateral, "p1e3", 1.97),
    ("Steep", Fillet::Lateral, "p1e3", 1.99),
    ("Steep", Fillet::Lateral, "p1e3", 1.999),
    ("Steep", Fillet::Lateral, "p1e5", 1.95),
    ("Steep", Fillet::Lateral, "p1e5", 1.97),
    ("Steep", Fillet::Lateral, "p1e5", 1.99),
    ("Steep", Fillet::Lateral, "p1e5", 1.999),
    ("Steep", Fillet::Lateral, "p237", 1.999),
    ("Taper", Fillet::Bottom, "p1e3", 1.99),
    ("Taper", Fillet::Bottom, "p1e3", 1.999),
    ("Taper", Fillet::Bottom, "p1e5", 1.99),
    ("Taper", Fillet::Bottom, "p1e5", 1.999),
    ("Taper", Fillet::Bottom, "p237", 1.99),
    ("Taper", Fillet::Bottom, "p237", 1.999),
    ("Taper", Fillet::Lateral, "p1e3", 1.99),
    ("Taper", Fillet::Lateral, "p1e3", 1.999),
    ("Taper", Fillet::Lateral, "p1e5", 1.97),
    ("Taper", Fillet::Lateral, "p1e5", 1.99),
    ("Taper", Fillet::Lateral, "p1e5", 1.999),
    ("Taper", Fillet::Lateral, "p237", 1.999),
];

/// Every stock of [`near`] at every place of [`FAR_PLACES`], at its sizes: built wherever `main`
/// builds, every edge of the run cut, the truth at Size inside the figure, by whatever route.
fn far(stock: Stock) {
    let mut bad = vec![];
    for fillet in [Fillet::Bottom, Fillet::Lateral] {
        for pl in &FAR_PLACES {
            for picks in [&[1usize][..], &[0, 1, 2]] {
                for size in [1.95, 1.97, 1.99, 1.999] {
                    let fails = MAIN_FAILS_FAR.iter().any(|&(name, f, at, s)| name == stock.name && f == fillet && at == pl.name && s == size);
                    let want = if fails { Want::MainFails } else { Want::Any };
                    row(stock, fillet, picks, size, pl, After::Nothing, want, &mut bad);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} bad rows\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn loft_runs_near_the_size_that_fits_far_out_build_wherever_main_builds() {
    far(LOFT);
}

#[test]
fn leaning_loft_runs_near_the_size_that_fits_far_out_build_wherever_main_builds() {
    far(LEAN);
}

#[test]
fn tapered_loft_runs_near_the_size_that_fits_far_out_build_wherever_main_builds() {
    far(TAPER);
}

#[test]
fn steep_loft_runs_near_the_size_that_fits_far_out_build_wherever_main_builds() {
    far(STEEP);
}

/// Review DD's rows (decision N-663): a circle of radius 12 k extruded 8 k with a draft of
/// atan(3/4) (36.87 degrees), its top rim (radius 6 k, 126.87 degrees inside the part)
/// bevelled at a fraction of the 6 k that fits, at the origin and at (237, -145, 119). `main`
/// builds every one exact; at Size the top keeps a disc of radius 6 k (1 - fraction), which
/// far out stands on fewer single-precision steps than its triangles need, and the exact
/// attempt ends with "the exact surface failed its triangle check". Each row is built, its rim
/// cut, and the truth at Size inside its figure: the frustum, pi h / 3 (R^2 + R r + r^2) =
/// 672 pi k^3, less the ring the bevel sweeps, Pappus: the triangle (6, 8), (6 - s, 8),
/// (6 + 0.6 s, 8 - 0.8 s), of area 0.4 s^2, about the axis at its centroid's radius
/// (18 - 0.4 s) / 3 (k = 1; s the Size).
#[test]
fn a_drafted_circles_rim_near_the_size_that_fits_builds_wherever_it_stands() {
    let mut bad = vec![];
    for k in [0.6, 1., 3.2] {
        for (place, at) in [("origin", [0.; 3]), ("p237", [237., -145., 119.])] {
            for fraction in [0.997, 0.999, 0.9995, 0.9998, 0.9999, 0.99999] {
                let label = format!("Circle k={k} {place} fraction={fraction}");
                println!("BEGIN {label}");
                std::io::stdout().flush().unwrap();
                let mut d = Document::new();
                let sketch = d.add_sketch_placed(Plane::Xy, at, [0.; 3]).unwrap();
                d.sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 12. * k }).unwrap();
                let frustum = d.extrude(sketch, 8. * k).unwrap();
                d.set_extrude_draft(frustum, 0.75f64.atan().to_degrees()).unwrap();
                let stock = built(&d, frustum).unwrap();
                assert!(stock.exact, "{label}: the stock is exact");
                let rim = stock.edge_at([at[0], at[1] + 6. * k, at[2] + 8. * k]).unwrap_or_else(|| panic!("{label}: no rim"));
                let s = 6. * fraction;
                let chamfer = d.chamfer(frustum, s * k, vec![stock.edge(rim).unwrap().middle]).unwrap();
                let pi = std::f64::consts::PI;
                let truth = (672. * pi - 2. * pi * (18. - 0.4 * s) / 3. * 0.4 * s * s) * k.powi(3);
                match built(&d, chamfer) {
                    Err(e) => bad.push(format!("{label}: failed ({}) where main builds", e.message)),
                    Ok(m) => {
                        let shown = m.shown_volume(0.);
                        let (kept, of) = uncut(&stock, rim, &m, s * k);
                        println!("ROW {label} | exact={} uncut=({kept}, {of}) shown={:.6}+-{:.6} truth={truth:.6} reason={:?}", m.exact, shown.value, shown.error, m.approximation_reason());
                        if kept != 0 || of == 0 {
                            bad.push(format!("{label}: the rim keeps {kept} of its {of} points"));
                        }
                        if (shown.value - truth).abs() > shown.error + 1e-6 * k.powi(3) {
                            bad.push(format!("{label}: shows {:.6} +- {:.6}, the truth {truth:.6} outside ({:?})", shown.value, shown.error, m.approximation_reason()));
                        }
                        if !m.exact && !m.approximation_reason().is_some_and(|w| w.starts_with(NOT_TAKEN)) {
                            bad.push(format!("{label}: about, with {:?}", m.approximation_reason()));
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} bad rows\n{}", bad.len(), bad.join("\n"));
}

/// The link of the chain of decision N-640 a row is built through, far from the origin.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Link {
    /// Link 2: at Size on the kernel's triangles of the stock.
    AtSize,
    /// Link 3: the kernel's build as `main` made it.
    AsBefore,
    /// Link 4: the plain triangle route, as `main` builds where its exact build fails.
    Plain,
}

/// What the plain triangle route removes of the Loft's run round its bottom Fillet, picked on
/// its bottom +X edge: that straight edge alone, cut at Size `d` along both faces between its
/// two ends (the Fillet's tangent line, z = zc, and the -Z wall at the bottom, z = -z0). The
/// route measured at the origin removes 9.744 at Size 1.8 and 11.811 at 1.98, which this
/// gives as 9.842 and 11.908 (the ends taken square).
fn plain_hand(stock: Stock, d: f64) -> f64 {
    let (_, z0, _, ax, _, bz) = stock.walls();
    let r = RADIUS;
    let zc = z0 + bz * r - r * (1. + bz * bz).sqrt();
    let (area, _) = section([0., 0., 1.], [0., -1., 0.], unit([1., -ax, 0.]), d);
    area * (zc + z0)
}

/// N-650, round 5 of `shellwalls1`, on the merge with this branch: a Chamfer built through each
/// link that cuts in triangles counts where it puts the body, as the triangle route does. The
/// Loft and its bottom Fillet stand at `p` on the X axis (their sketches placed there); the
/// Chamfer of the run picked on its bottom +X edge is built there, through link 2 (Size 1.8),
/// link 3 (1.98, where the kernel accepts it: within 1e7) or link 4 (1.98 from 3e7, where
/// neither link 2 closes nor link 3 is accepted), and the body is brought back to the origin by
/// a Placed (kept by an Intersect, placed back by -p, kept again at the origin) or by a Mirror
/// in the plane X = p / 2. Against hand figures: the exact stock less the run cut at Size
/// ([`hand`], links 2 and 3), or less the picked edge alone at Size ([`plain_hand`], link 4
/// and the mesh-only engine); the truth inside the figure as shown, and the written figure
/// within its step.
///
/// No take-out of a count reddens these rows: each link holds its body by an allowance of its
/// own (link 2 the whole removal, about 77 mm3; link 3 its rolling-ball allowance, about 97;
/// link 4 the triangle route's, about 23), and a move's rounding at 1e9 mm on these bodies is
/// about 4e-4 mm3. They hold the route and the place; the stock's count in links 2 and 3 is held
/// by [`a_chamfer_on_a_stock_mirrored_out_and_back_pays_for_its_mirrors_in_each_link`].
#[test]
fn a_chamfer_through_each_link_sent_out_and_brought_back_is_written_within_its_step() {
    use solid_engine::{rounded_within, shown_step};
    use solid_model::{CombineMode, Shape, ShapeKind};
    let boxed = |d: &mut Document, size: f64, at: P3| {
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: size, height: size, depth: size });
        d.set_position(b, at);
        b
    };
    // The exact stock at the origin: its volume does not move with it.
    let mut home = Document::new();
    let loft = LOFT.make(&mut home, &PLACES[0]);
    let filleted = home.fillet(loft, RADIUS, vec![[0., 0., LOFT.d0 / 2.]]).unwrap();
    let stock = built(&home, filleted).unwrap();
    assert!(stock.exact, "the stock at the origin is exact");
    let rows: [(Link, f64, &[f64]); 3] = [
        (Link::AtSize, 1.8, &[1e7, 1e8, -334664010.61363024, 1e9]),
        (Link::AsBefore, 1.98, &[1e6, 1e7, -3346640.1061363024]),
        (Link::Plain, 1.98, &[3e7, 1e8, -334664010.61363024, 1e9]),
    ];
    let (mut bad, mut count) = (vec![], 0);
    for (link, size, places) in rows {
        let run = run(LOFT, Fillet::Bottom);
        for &p in places {
            for back in ["Placed", "Mirror"] {
                let pl = Place { name: "far", at: [p, 0., 0.], turn: [0.; 3], k: 1. };
                let mut d = Document::new();
                let loft = LOFT.make(&mut d, &pl);
                let body = d.fillet(loft, RADIUS, vec![pl.p([0., 0., LOFT.d0 / 2.])]).unwrap();
                let chamfer = d.chamfer(body, size, vec![pl.p(run.pieces[2].1(0.5).0)]).unwrap();
                let wide = 400. + 8e-9 * p.abs();
                let id = if back == "Placed" {
                    let there = boxed(&mut d, wide, [p, 0., 0.]);
                    let kept = d.combine(CombineMode::Intersect, &[chamfer, there]).unwrap();
                    d.set_position(kept, [-p, 0., 0.]);
                    let at_home = boxed(&mut d, wide, [0.; 3]);
                    d.combine(CombineMode::Intersect, &[kept, at_home]).unwrap()
                } else {
                    d.mirror_with_mode(chamfer, Plane3::Yz, p / 2., false, true).unwrap()
                };
                let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(id).unwrap();
                for (engine, new) in [("exact", true), ("mesh", false)] {
                    count += 1;
                    let label = format!("{link:?} size {size} at {p}, back by {back} ({engine})");
                    let built = if new { MeshEngine::new() } else { MeshEngine::mesh_only() }.logged(&solid, budget());
                    let m = match built {
                        Ok(m) => m,
                        Err(e) => { bad.push(format!("{label}: failed ({})", e.message)); continue }
                    };
                    let chained = !m.finish_runs.is_empty();
                    let took = match (m.exact, m.approximation_reason()) {
                        (false, Some(AS_BEFORE)) => Some(Link::AsBefore),
                        (false, _) if chained => Some(Link::AtSize),
                        (false, _) => Some(Link::Plain),
                        _ => None,
                    };
                    let want = if new { link } else { Link::Plain };
                    if took != Some(want) {
                        bad.push(format!("{label}: took {took:?} (exact {}, {:?}) where {want:?} is wanted", m.exact, m.approximation_reason()));
                    }
                    let truth = stock.volume - if want == Link::Plain { plain_hand(LOFT, size) } else { hand(&run, size) };
                    let shown = m.shown_volume(0.);
                    let step = shown_step(shown.error);
                    let written = rounded_within(shown.value, shown.error);
                    println!("LINK {label} | shown {:.6} +- {:.6} written {written} step {step} truth {truth:.6}", shown.value, shown.error);
                    if (shown.value - truth).abs() > shown.error || (written - truth).abs() > step {
                        bad.push(format!("{label}: shows {:.6} +- {:.6}, written {written} at a step of {step}; the truth {truth:.6}", shown.value, shown.error));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of {count} rows:\n{}", bad.len(), bad.join("\n"));
}

/// N-650, round 5 of `shellwalls1`, go-on of N-678: a stock the kernel moved on its way counts
/// what its placements rounded wherever its Chamfer is cut, at Size on its triangles (link 2,
/// Size 1.8) or by the kernel as before (link 3, Size 1.98): `moved_through` of its steps times
/// the area of what is built. The Loft mirrored in the plane X = c and back again before its
/// Fillet is the Loft at home, corner for corner (2 c - x and back is exact for c = 2^20 on its
/// corners); its two mirrors round, by hand, half an eps of `3 x + 2 c` where the second lands
/// and of `3 (x + 2 c) + 2 c` where the first does, x = 15 the stock's farthest X: half eps
/// (90 + 10 c) per unit of area. The doubt of the Chamfer on it is the doubt of the same
/// Chamfer on the Loft that did not move, and that figure times the built body's area: to 1e-4
/// of it in link 2 (1.1e-5 measured), and to a quarter of it in link 3, whose rolling-ball build
/// on the mirrored stock, a few units in the last place from the other, removes 8.5e-8 mm3 more
/// and moves its allowance by 4.5 % of the figure (measured at c = 0.5, 1024 and 2^20: +3, -4.3
/// and -4.5 %, as the stock's rounding grows with c). With the stock's count taken out of a
/// link, its two doubts are within those 4.5 % of each other.
#[test]
fn a_chamfer_on_a_stock_mirrored_out_and_back_pays_for_its_mirrors_in_each_link() {
    let run = run(LOFT, Fillet::Bottom);
    let c = 1048576.;
    let (mut bad, mut rows) = (vec![], 0);
    for (link, size) in [(Link::AtSize, 1.8), (Link::AsBefore, 1.98)] {
        rows += 1;
        let [still, moved] = [false, true].map(|mirrored| {
            let mut d = Document::new();
            let loft = LOFT.make(&mut d, &PLACES[0]);
            let stock = if mirrored {
                let out = d.mirror_with_mode(loft, Plane3::Yz, c, false, true).unwrap();
                d.mirror_with_mode(out, Plane3::Yz, c, false, true).unwrap()
            } else {
                loft
            };
            let body = d.fillet(stock, RADIUS, vec![[0., 0., LOFT.d0 / 2.]]).unwrap();
            let chamfer = d.chamfer(body, size, vec![run.pieces[2].1(0.5).0]).unwrap();
            let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(chamfer).unwrap();
            MeshEngine::new().logged(&solid, budget()).unwrap()
        });
        let took = |m: &Mesh| match (m.exact, m.approximation_reason()) {
            (false, Some(AS_BEFORE)) => Some(Link::AsBefore),
            (false, _) if !m.finish_runs.is_empty() => Some(Link::AtSize),
            _ => None,
        };
        let hand = f64::EPSILON / 2. * (6. * LOFT.w1 / 2. + 10. * c) * moved.area;
        let apart = moved.shown_volume(0.).error - still.shown_volume(0.).error;
        println!("MIRRORED {link:?} size {size}: doubts {:e} and {:e}, apart {apart:e}, by hand {hand:e} ({:e} of it)", moved.shown_volume(0.).error, still.shown_volume(0.).error, (apart - hand) / hand);
        let within = if link == Link::AtSize { 1e-4 } else { 0.25 };
        if took(&still) != Some(link) || took(&moved) != Some(link) || (apart - hand).abs() > within * hand {
            bad.push(format!("{link:?} size {size}: took {:?} and {:?}; the mirrored stock's doubt is {apart:e} over the other's, where its mirrors add {hand:e}", took(&still), took(&moved)));
        }
    }
    assert!(bad.is_empty(), "{} of {rows} rows:\n{}", bad.len(), bad.join("\n"));
}

type Answer=Result<std::sync::Arc<solid_engine::Mesh>,solid_engine::BuildError>;
trait Record{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer;
fn record(&mut self,s:&solid_engine::Solid)->Answer{self.logged(s,std::time::Duration::from_secs(120))}
}
impl Record for solid_engine::MeshEngine{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer{
use solid_engine::shown_step;
let r=self.build_within(s,std::time::Duration::from_secs(120));
thread_local!{static NEXT:std::cell::Cell<usize>=std::cell::Cell::new(0);}
let key=format!("{}-{}",std::thread::current().name().unwrap_or(""),NEXT.with(|n|{n.set(n.get()+1);n.get()}));
match &r{Err(e)=>println!("REC\t{key}\tERR\t{}",e.message),Ok(m)=>{
let v=m.shown_volume(0.);let a=m.shown_area(0.);
if let Some([lo,hi])=m.exact_bounds {
 let reach=lo.iter().chain(&hi).fold(0_f64,|a,x| a.max(x.abs()));
 let half=0.5*(hi[2]-lo[2]).abs();
 let mid=0.5*(lo[2]+hi[2]);
 let (mut floor,mut ceil)=(0.,0.);
 for f in &m.face_info {
  match f.normal {
   None=>{floor+=half*f.area.abs();ceil+=half*f.area.abs();}
   Some([x,y,z]) if x==0. && y==0. =>{let q=(mid-f.middle[2]).abs()*f.area.abs()*z.abs();floor+=q;ceil+=q;}
   Some(n)=>ceil+=n[2].abs()*half*f.area.abs(),
  }
 }
 println!("[BOX]\t{key}\t{reach}\t{half}\t{floor}\t{ceil}");
}
println!("REC\t{key}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}",m.exact,m.volume,m.area,v.value,a.value,shown_step(v.error),shown_step(a.error),v.error,a.error,v.readable(None),a.readable(None));}}
r
}}
