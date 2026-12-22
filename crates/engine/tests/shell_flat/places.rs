//! N-635, round 3 of `shellwalls1`. The stocks the flat route takes, by openings, wall,
//! scale and place: each built Shell is written within its step of the hand figure, with
//! every side where the stock and the wall put it, or refused in the cut's words. Bodies
//! 1e5 and 1e6 lengths from the origin were once written up to twelve steps from their hand
//! figures (their corners round to the doubles at their place, which the bound left out),
//! and an L or a T there whose wall was finer than those doubles came back with a third of
//! its area missing and no word.
use super::table::{hand, stocks};
use solid_engine::{
    rounded_within, shown_step, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Profile, Segment, Solid,
};

type V2 = [f64; 2];

fn outline(points: &[V2]) -> Profile {
    let segments = points[1..].iter().map(|&to| Segment::Line { to }).collect();
    Profile { outlines: vec![Outline::Path { start: points[0], segments }] }
}

const STOCKS: [&str; 6] = ["Block", "six", "L", "T", "draft", "edge"];
const WALLS: [f64; 4] = [0.05, 0.057, 0.5, 5.];
const SCALES: [f64; 10] = [1., 10., 1e2, 1e3, 1e4, 1e5, 1e6, 5e6, 1e7, 5e7];
// At the origin, 3 km off on every axis, and 10, 1e5 and 1e6 times a length of the stock
// off on every axis (`case`).
const PLACES: [(f64, f64); 5] = [(0., 0.), (3e6, 0.), (0., 10.), (0., 1e5), (0., 1e6)];

fn cross(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn minus(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}

/// A prism: a counter-clockwise profile (u, v) swept along w over [-h, h]; `map` gives the
/// axes of u, v and w. The third opening is the profile's edge `side`.
struct Prism {
    profile: Vec<V2>,
    h: f64,
    map: [usize; 3],
    side: usize,
}

struct Hand {
    figures: [f64; 5],
    /// The planes (outward normal, offset) the faces stand on; empty where not worked out.
    planes: Vec<([f64; 3], f64)>,
}

impl Prism {
    fn at(&self, u: f64, v: f64, w: f64) -> [f64; 3] {
        let mut r = [0.; 3];
        r[self.map[0]] = u;
        r[self.map[1]] = v;
        r[self.map[2]] = w;
        r
    }

    /// The section left between the profile and its inset is cut, edge by edge, into
    /// trapezoids of height the edge's offset, so that nothing cancels at any scale.
    fn hand(&self, t: f64, n: usize, place: [f64; 3]) -> Option<Hand> {
        let p = &self.profile;
        let m = p.len();
        let d: Vec<f64> = (0..m).map(|i| if n == 3 && i == self.side { 0. } else { t }).collect();
        let len: Vec<f64> = (0..m).map(|i| minus(p[(i + 1) % m], p[i]).iter().map(|x| x * x).sum::<f64>().sqrt()).collect();
        let dir: Vec<V2> = (0..m).map(|i| minus(p[(i + 1) % m], p[i]).map(|x| x / len[i])).collect();
        let inward: Vec<V2> = dir.iter().map(|e| [-e[1], e[0]]).collect();
        // The inner corner i about p[i]: on both neighbouring edges' offset lines.
        let q: Vec<V2> = (0..m)
            .map(|i| {
                let j = (i + m - 1) % m;
                let (a, b) = (inward[j], inward[i]);
                let det = cross(a, b);
                [(d[j] * b[1] - d[i] * a[1]) / det, (a[0] * d[i] - b[0] * d[j]) / det]
            })
            .collect();
        let inner: Vec<f64> = (0..m).map(|i| len[i] + (q[(i + 1) % m][0] - q[i][0]) * dir[i][0] + (q[(i + 1) % m][1] - q[i][1]) * dir[i][1]).collect();
        if inner.iter().any(|&x| !(x > 0.)) {
            return None;
        }
        let (mut twice, mut cx, mut cy) = (0., 0., 0.);
        for i in 0..m {
            let (a, b) = (minus(p[i], p[0]), minus(p[(i + 1) % m], p[0]));
            let c = cross(a, b);
            twice += c;
            cx += (a[0] + b[0]) * c;
            cy += (a[1] + b[1]) * c;
        }
        let outer = twice / 2.;
        assert!(outer > 0., "the profile runs counter-clockwise");
        let c0 = [p[0][0] + cx / (3. * twice), p[0][1] + cy / (3. * twice)];
        let (mut s, mut mx, mut my) = (0., 0., 0.);
        for i in 0..m {
            let o = len[i];
            let (q1, q0) = (q[(i + 1) % m], q[i]);
            let end = [o * dir[i][0], o * dir[i][1]];
            let corner = [end[0] + q1[0], end[1] + q1[1]];
            let parts = [(cross(end, q1) / 2., end, corner), ((cross(end, q0) + cross(q1, q0)) / 2., corner, q0)];
            for (area, b, c) in parts {
                s += area;
                mx += area * (p[i][0] + (b[0] + c[0]) / 3.);
                my += area * (p[i][1] + (b[1] + c[1]) / 3.);
            }
        }
        let ring = [mx / s, my / s];
        let floor = outer - s;
        let c_floor = [(outer * c0[0] - s * ring[0]) / floor, (outer * c0[1] - s * ring[1]) / floor];
        let (p0, p1): (f64, f64) = (len.iter().sum(), inner.iter().sum());
        let l = 2. * self.h;
        let (v, a, cu, cw) = if n == 1 {
            let v = l * s + t * floor;
            let c = [0, 1].map(|k| (l * s * ring[k] + t * floor * c_floor[k]) / v);
            (v, l * p0 + (l - t) * p1 + 2. * outer, c, t * floor * (t / 2. - self.h) / v)
        } else {
            let rim: f64 = (0..m).map(|i| if d[i] == 0. { len[i] - inner[i] } else { len[i] + inner[i] }).sum();
            (l * s, 2. * s + l * rim, ring, 0.)
        };
        let c = self.at(cu[0], cu[1], cw);
        let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| a[k] * b[k]).sum::<f64>();
        let mut planes = vec![];
        for i in 0..m {
            let out = self.at(-inward[i][0], -inward[i][1], 0.);
            let corner = self.at(p[i][0], p[i][1], 0.);
            let offset = dot(out, corner) + dot(out, place);
            planes.push((out, offset));
            if d[i] > 0. {
                planes.push((out.map(|x| -x), -offset + d[i]));
            }
        }
        let w = self.at(0., 0., 1.);
        let at = dot(w, place);
        planes.extend([(w, at + self.h), (w.map(|x| -x), self.h - at)]);
        if n == 1 {
            planes.push((w, at - self.h + t));
        }
        // Edges on one line (the T's stem) give one plane.
        planes.dedup_by(|x, y| x == y);
        let mut unique: Vec<([f64; 3], f64)> = vec![];
        for plane in planes {
            if !unique.contains(&plane) {
                unique.push(plane);
            }
        }
        Some(Hand { figures: [v, a, c[0] + place[0], c[1] + place[1], c[2] + place[2]], planes: unique })
    }

    fn solid(&self, t: f64, n: usize, place: [f64; 3], size: Option<[f64; 3]>) -> Solid {
        let stock = match size {
            Some(size) => Solid::Box { size },
            None => Solid::Extrude { profile: outline(&self.profile), plane: Plane::Xy, height: 2. * self.h, both: true },
        };
        let m = self.profile.len();
        let (a, b) = (self.profile[self.side], self.profile[(self.side + 1) % m]);
        let e = minus(b, a);
        let l = e.iter().map(|x| x * x).sum::<f64>().sqrt();
        let (p0, p1, p2) = (self.profile[0], self.profile[1], self.profile[m - 1]);
        let inside = [0, 1].map(|k| p0[k] + 0.1 * (p1[k] - p0[k]) + 0.1 * (p2[k] - p0[k]));
        let moved = |p: [f64; 3]| [0, 1, 2].map(|k| p[k] + place[k]);
        let picks = [
            FacePick { point: moved(self.at(inside[0], inside[1], self.h)), normal: self.at(0., 0., 1.) },
            FacePick { point: moved(self.at(inside[0], inside[1], -self.h)), normal: self.at(0., 0., -1.) },
            FacePick { point: moved(self.at((a[0] + b[0]) / 2., (a[1] + b[1]) / 2., 0.)), normal: self.at(e[1] / l, -e[0] / l, 0.) },
        ];
        let stock = if place == [0.; 3] { stock } else { Solid::Placed { solid: Box::new(stock), position: place, rotation: [0.; 3] } };
        Solid::Shell { solid: Box::new(stock), thickness: t, open: picks[..n].to_vec() }
    }
}

fn prism(kind: &str, g: f64) -> (Prism, Option<[f64; 3]>) {
    let (x, y, c) = (40. * g, 30. * g, 20. * g);
    let z = 20. * g;
    match kind {
        // The Box of `walls.rs` in the app: 20 x 24 x 12 a unit, its Y ends and +X open.
        "Block" => (
            Prism { profile: vec![[-10. * g, -6. * g], [10. * g, -6. * g], [10. * g, 6. * g], [-10. * g, 6. * g]], h: 12. * g, map: [0, 2, 1], side: 1 },
            Some([20. * g, 24. * g, 12. * g]),
        ),
        "six" => {
            let b = 10. * g;
            (Prism { profile: vec![[-x, -y], [x, -y], [x, y - b], [x - b, y], [-x + b, y], [-x, y - b]], h: z, map: [0, 1, 2], side: 1 }, None)
        }
        "L" => (Prism { profile: vec![[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]], h: z, map: [0, 1, 2], side: 1 }, None),
        _ => (
            Prism { profile: vec![[-x, -y], [0., -y], [0., -c / 2.], [x, -c / 2.], [x, c / 2.], [0., c / 2.], [0., y], [-x, y]], h: z, map: [0, 1, 2], side: 3 },
            None,
        ),
    }
}

/// The recipe and its hand figures. The bevelled and drafted stocks are those of `table.rs`
/// with their bevel a quarter of the depth; their centre and sides are not worked out by hand.
fn case(kind: &str, n: usize, t: f64, g: f64, (far, sizes): (f64, f64)) -> (Solid, Option<Hand>) {
    // The Block's diagonal; for the others a little under theirs (sqrt(11600) g).
    let size = if kind == "Block" { 1120_f64.sqrt() } else { 10400_f64.sqrt() } * g;
    let place = [far + sizes * size; 3];
    if matches!(kind, "draft" | "edge") {
        let c = 10. * g;
        let Solid::Shell { solid, thickness, open } = stocks::make(kind, t, c, n, g) else { unreachable!() };
        let solid = if place == [0.; 3] { *solid } else { Solid::Placed { solid, position: place, rotation: [0.; 3] } };
        let open = open.into_iter().map(|p| FacePick { point: [0, 1, 2].map(|k| p.point[k] + place[k]), ..p }).collect();
        let (v, a) = hand::figures(kind, g, t, c, n);
        return (Solid::Shell { solid: Box::new(solid), thickness, open }, Some(Hand { figures: [v, a, f64::NAN, f64::NAN, f64::NAN], planes: vec![] }));
    }
    let (p, size) = prism(kind, g);
    (p.solid(t, n, place, size), p.hand(t, n, place))
}

/// What is wrong with one built row, against its hand figures.
fn misses(m: &Mesh, hand: &Hand, t: f64) -> Vec<String> {
    let mut bad = vec![];
    let (v, a) = (m.shown_volume(0.), m.shown_area(0.));
    let (c, e) = m.shown_centre(0.);
    for (j, (value, error)) in [(v.value, v.error), (a.value, a.error), (c[0], e), (c[1], e), (c[2], e)].into_iter().enumerate() {
        let truth = hand.figures[j];
        if truth.is_nan() {
            continue;
        }
        let step = shown_step(error);
        let written = format!("{:.3}", rounded_within(value, error)).parse::<f64>().unwrap();
        if !((written - truth).abs() <= step + 1e-9) {
            bad.push(format!("{} written {written} vs {truth} step {step} (raw {value}, error {error})", ["volume", "area", "centre X", "centre Y", "centre Z"][j]));
        }
    }
    // A face stands on a plane of its direction to the rounding of the coordinates at its
    // place, and every plane further than that from the others carries a face.
    let mut carried = vec![false; hand.planes.len()];
    let mut far: f64 = 0.;
    for (_, tri) in m.face_triangles() {
        far = tri.iter().flatten().fold(far, |f, x| f.max(x.abs()));
    }
    let slack = 8. * f64::EPSILON * far;
    for (_, [a, b, c]) in m.face_triangles() {
        let [u, w] = [[0, 1, 2].map(|i| b[i] - a[i]), [0, 1, 2].map(|i| c[i] - a[i])];
        let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
        let length = n.iter().map(|x| x * x).sum::<f64>().sqrt();
        // A fan can leave a triangle of no area along an edge: it stands on no plane.
        if length == 0. {
            continue;
        }
        let on = |(normal, offset): &([f64; 3], f64)| {
            (0..3).map(|k| normal[k] * n[k]).sum::<f64>() > 0.999 * length
                && [a, b, c].iter().all(|p| ((0..3).map(|k| normal[k] * p[k]).sum::<f64>() - offset).abs() <= slack)
        };
        match hand.planes.iter().position(on) {
            Some(k) => carried[k] = true,
            None if !hand.planes.is_empty() => {
                let near = hand.planes.iter().map(|(normal, offset)| {
                    let along = (0..3).map(|k| normal[k] * n[k]).sum::<f64>() / length;
                    let off = [a, b, c].iter().map(|p| ((0..3).map(|k| normal[k] * p[k]).sum::<f64>() - offset).abs()).fold(0., f64::max);
                    (along, off)
                }).filter(|x| x.0 > 0.5).collect::<Vec<_>>();
                bad.push(format!("a face at {a:?} {b:?} {c:?} is on no side: normal {:?} slack {slack} near {near:?}", n.map(|x| x / length)))
            }
            None => {}
        }
    }
    if t > 10. * slack && carried.contains(&false) {
        bad.push(format!("sides without a face: {:?}", hand.planes.iter().zip(&carried).filter(|p| !p.1).map(|p| p.0).collect::<Vec<_>>()));
    }
    bad
}

fn rows(engine: impl Fn() -> MeshEngine, scales: &[f64]) -> (usize, usize, Vec<String>) {
    let (mut built, mut refused, mut bad) = (0, 0, vec![]);
    for kind in STOCKS {
        let openings: &[usize] = if matches!(kind, "draft" | "edge") { &[1, 2] } else { &[1, 2, 3] };
        for &n in openings {
            for t in WALLS {
                for &g in scales {
                    for place in PLACES {
                        let (solid, hand) = case(kind, n, t, g, place);
                        let hand = hand.expect("no wall vanishes in these stocks");
                        let label = format!("{kind} open {n} wall {t} scale {g} place {place:?}");
                        match engine().build(&solid) {
                            Ok(m) => {
                                built += 1;
                                if m.exact {
                                    bad.push(format!("{label}: exact"));
                                }
                                bad.extend(misses(&m, &hand, t).into_iter().map(|e| format!("{label}: {e}")));
                            }
                            // Far out the wall can be lost to the coordinates' rounding: refused,
                            // in the cut's words. At the origin and 3 km out every row builds.
                            Err(e) => {
                                refused += 1;
                                let words = [
                                    format!("The body could not be hollowed with {t} mm walls. Try a thinner wall."),
                                    "The shell did not leave the requested walls and cavity. Try another thickness.".into(),
                                ];
                                if place.1 < 1e5 || !words.contains(&e.message) {
                                    bad.push(format!("{label}: refused, {}", e.message));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (built, refused, bad)
}

#[test]
fn flat_shells_at_every_scale_and_place_are_written_within_their_step() {
    let (built, refused, bad) = rows(MeshEngine::mesh_only, &SCALES);
    assert!(bad.is_empty(), "{} rows:\n{}", bad.len(), bad.join("\n"));
    // Every row at the origin, 3 km and 10 lengths out builds (1920); further out a wall
    // that the doubles there cannot place to a hundredth of itself is refused (568 of 1280).
    assert_eq!((built, refused), (2632, 568));
}

/// From 1e4 up the exact kernel refuses the size and the flat route answers.
#[test]
fn large_flat_shells_on_the_exact_route_are_written_within_their_step() {
    let (built, refused, bad) = rows(MeshEngine::new, &SCALES[4..]);
    assert!(bad.is_empty(), "{} rows:\n{}", bad.len(), bad.join("\n"));
    assert_eq!((built, refused), (1352, 568));
}
