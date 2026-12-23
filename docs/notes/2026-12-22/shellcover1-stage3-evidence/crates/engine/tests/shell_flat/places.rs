//! N-635 and N-650, rounds 3 and 4 of `shellwalls1`. The stocks the flat route takes, by
//! openings, wall, scale and place: each built Shell is written within its step of the hand
//! figure, volume, area and centre, with every side where the stock and the wall put it, or
//! refused in the cut's words. Bodies 1e5 and 1e6 lengths from the origin were once written up
//! to twelve steps from their hand figures (their corners round to the doubles at their place,
//! which the bound left out), and an L or a T there whose wall was finer than those doubles
//! came back with a third of its area missing and no word. Past 2.8e11 mm the centre was then
//! written to 0.001 with no doubt at all, up to 199 steps out: the body's size was read from
//! the display's f32 box, which collapses there (review CW, finding 1).
use super::table::{hand, stocks};
use solid_engine::{
    rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Profile, Segment, Solid,
};
use std::time::Duration;

type V2 = [f64; 2];
type V3 = [f64; 3];

fn outline(points: &[V2]) -> Profile {
    let segments = points[1..].iter().map(|&to| Segment::Line { to }).collect();
    Profile { outlines: vec![Outline::Path { start: points[0], segments }] }
}

const STOCKS: [&str; 6] = ["Block", "six", "L", "T", "draft", "edge"];
const WALLS: [f64; 4] = [0.05, 0.057, 0.5, 5.];
const SCALES: [f64; 10] = [1., 10., 1e2, 1e3, 1e4, 1e5, 1e6, 5e6, 1e7, 5e7];
/// A place: `far` mm and `sizes` times a length of the stock (`case`) along `towards`, and
/// `aside` times the scale more along X. At the origin; 3 km off on every axis; 10, 1e5 and
/// 1e6 lengths off on every axis; 1e6 lengths along X alone; 0.71e5 lengths off on every axis
/// the other way; a place that is no multiple of the length, off by a different share on
/// each axis (review CW's G1); and one 12 km out that is no multiple of anything, where the
/// middle of a corner cell fell off the diagonal of a square side and an L lost a strip of its
/// wall (round 4 of `shellwalls1`).
const PLACES: [(f64, f64, V3, f64); 9] = [
    (0., 0., [1., 1., 1.], 0.),
    (3e6, 0., [1., 1., 1.], 0.),
    (0., 10., [1., 1., 1.], 0.),
    (0., 1e5, [1., 1., 1.], 0.),
    (0., 1e6, [1., 1., 1.], 0.),
    (0., 1e6, [1., 0., 0.], 0.),
    (0., 0.71e5, [-1., -1., -1.], 0.),
    (0., 1e5, [1.37, -0.71, 2.9], 0.123),
    (1., 0., [12345.678, -2345.6, 777.7], 0.),
];

fn cross(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn minus(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: V3, b: V3) -> f64 {
    (0..3).map(|k| a[k] * b[k]).sum()
}

/// A prism: a counter-clockwise profile (u, v) swept along w over [-h, h]; `map` gives the
/// axes of u, v and w. The third opening is the profile's edge `side`; a single opening is
/// at +w, or at -w where `below`.
struct Prism {
    profile: Vec<V2>,
    h: f64,
    map: [usize; 3],
    side: usize,
    below: bool,
}

struct Hand {
    figures: [f64; 5],
    /// The planes (outward normal, offset) the faces stand on.
    planes: Vec<(V3, f64)>,
}

impl Prism {
    fn at(&self, u: f64, v: f64, w: f64) -> V3 {
        let mut r = [0.; 3];
        r[self.map[0]] = u;
        r[self.map[1]] = v;
        r[self.map[2]] = w;
        r
    }

    /// The section left between the profile and its inset is cut, edge by edge, into
    /// trapezoids of height the edge's offset, so that nothing cancels at any scale.
    fn hand(&self, t: f64, n: usize, place: V3) -> Option<Hand> {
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
            let cw = t * floor * (t / 2. - self.h) / v;
            (v, l * p0 + (l - t) * p1 + 2. * outer, c, if self.below { -cw } else { cw })
        } else {
            let rim: f64 = (0..m).map(|i| if d[i] == 0. { len[i] - inner[i] } else { len[i] + inner[i] }).sum();
            (l * s, 2. * s + l * rim, ring, 0.)
        };
        let c = self.at(cu[0], cu[1], cw);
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
            planes.push(if self.below { (w.map(|x| -x), -(at + self.h - t)) } else { (w, at - self.h + t) });
        }
        Some(Hand { figures: [v, a, c[0] + place[0], c[1] + place[1], c[2] + place[2]], planes: unique(planes) })
    }

    fn solid(&self, t: f64, n: usize, size: Option<V3>) -> Solid {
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
        let picks = [
            FacePick { point: self.at(inside[0], inside[1], self.h), normal: self.at(0., 0., 1.) },
            FacePick { point: self.at(inside[0], inside[1], -self.h), normal: self.at(0., 0., -1.) },
            FacePick { point: self.at((a[0] + b[0]) / 2., (a[1] + b[1]) / 2., 0.), normal: self.at(e[1] / l, -e[0] / l, 0.) },
        ];
        Solid::Shell { solid: Box::new(stock), thickness: t, open: picks[..n].to_vec() }
    }
}

/// Edges on one line (the T's stem) give one plane.
fn unique(planes: Vec<(V3, f64)>) -> Vec<(V3, f64)> {
    let mut kept: Vec<(V3, f64)> = vec![];
    for plane in planes {
        if !kept.contains(&plane) {
            kept.push(plane);
        }
    }
    kept
}

fn prism(kind: &str, g: f64) -> (Prism, Option<V3>) {
    let (x, y, c) = (40. * g, 30. * g, 20. * g);
    let z = 20. * g;
    let shape = |profile: Vec<V2>, side: usize| Prism { profile, h: z, map: [0, 1, 2], side, below: false };
    match kind {
        // The Box of `walls.rs` in the app: 20 x 24 x 12 a unit, its Y ends and +X open.
        "Block" => (
            Prism { profile: vec![[-10. * g, -6. * g], [10. * g, -6. * g], [10. * g, 6. * g], [-10. * g, 6. * g]], h: 12. * g, map: [0, 2, 1], side: 1, below: false },
            Some([20. * g, 24. * g, 12. * g]),
        ),
        "six" => {
            let b = 10. * g;
            (shape(vec![[-x, -y], [x, -y], [x, y - b], [x - b, y], [-x + b, y], [-x, y - b]], 1), None)
        }
        "L" => (shape(vec![[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]], 1), None),
        // The Box of `table.rs` with its edge at (x, y) bevelled by a quarter of the depth,
        // open at -Z first: its section as a prism.
        "edge" => {
            let b = 10. * g;
            (Prism { below: true, ..shape(vec![[-x, -y], [x, -y], [x, y - b], [x - b, y], [-x, y]], 1) }, None)
        }
        _ => (shape(vec![[-x, -y], [0., -y], [0., -c / 2.], [x, -c / 2.], [x, c / 2.], [0., c / 2.], [0., y], [-x, y]], 3), None),
    }
}

/// `z2^n - z1^n` worked as `(z2 - z1)` times the sum of the mixed powers, so that a thin layer
/// keeps its digits at any scale.
fn layer(n: i32, z1: f64, z2: f64) -> f64 {
    (z2 - z1) * (0..n).map(|i| z2.powi(i) * z1.powi(n - 1 - i)).sum::<f64>()
}

/// The drafted stock of `table.rs`: an 80 x 60 rectangle a unit on Z = 0, drawn 40 up with its
/// sides leaning in by 10, open at its foot first. Its volume and area are `hand::figures`;
/// its centre and sides are worked here. A section at height z is 4 (x - s z)(y - s z), the
/// cavity's the same with x and y less t k (k the slant of a side, s its slope), and the shell
/// between them is 4 t k (x + y - t k - 2 s z): integrated without taking one from the other.
fn draft(g: f64, t: f64, n: usize, place: V3) -> Hand {
    let (x, y, h, c) = (40. * g, 30. * g, 40. * g, 10. * g);
    let s = c / h;
    let k = s.hypot(1.);
    let tk = t * k;
    let (lo, hi) = (0., if n == 1 { h - t } else { h });
    // The solid section's volume and moment over [z1, z2], and the shell's between the sides.
    let full = |z1: f64, z2: f64| {
        (
            4. * (x * y * layer(1, z1, z2) - s * (x + y) * layer(2, z1, z2) / 2. + s * s * layer(3, z1, z2) / 3.),
            4. * (x * y * layer(2, z1, z2) / 2. - s * (x + y) * layer(3, z1, z2) / 3. + s * s * layer(4, z1, z2) / 4.),
        )
    };
    let walls = (4. * tk * ((x + y - tk) * layer(1, lo, hi) - s * layer(2, lo, hi)), 4. * tk * ((x + y - tk) * layer(2, lo, hi) / 2. - 2. * s * layer(3, lo, hi) / 3.));
    let cap = full(hi, h);
    let (v, moment) = (walls.0 + cap.0, walls.1 + cap.1);
    // The sides out and in, the ring at the open foot, and at the head the ring or the head
    // and the cavity's ceiling.
    let ring = |z: f64| 4. * tk * (x + y - tk - 2. * s * z);
    let section = |z: f64, u: f64| 4. * (x - u - s * z) * (y - u - s * z);
    let head = if n == 1 { section(h, 0.) + section(h - t, tk) } else { ring(h) };
    let a = 4. * k * ((x + y) * h - s * h * h) + 4. * k * ((x + y - 2. * tk) * layer(1, lo, hi) - s * layer(2, lo, hi)) + ring(0.) + head;
    agree("drafted", g, [v, a], hand::figures("draft", g, t, c, n));
    let mut planes = vec![];
    for (nx, ny, half) in [(1., 0., x), (-1., 0., x), (0., 1., y), (0., -1., y)] {
        let out = [nx / k, ny / k, s / k];
        planes.push((out, half / k + dot(out, place)));
        planes.push((out.map(|v| -v), -(half / k - t) - dot(out, place)));
    }
    planes.extend([([0., 0., -1.], -place[2]), ([0., 0., 1.], h + place[2])]);
    if n == 1 {
        planes.push(([0., 0., -1.], -(h - t) - place[2]));
    }
    Hand { figures: [v, a, place[0], place[1], place[2] + moment / v], planes: unique(planes) }
}

/// The volume and area worked here and by `hand::figures`, which takes the cavity from the
/// stock and so keeps fewer digits as the scale grows (to about 1e-12 of the stock's).
fn agree(stock: &str, g: f64, [v, a]: [f64; 2], (volume, area): (f64, f64)) {
    assert!((volume - v).abs() <= 1e-9 * v + 1e-12 * 2e5 * g.powi(3), "the {stock} stock's volume by two hands: {v} and {volume}");
    assert!((area - a).abs() <= 1e-9 * a + 1e-12 * 2e4 * g.powi(2), "the {stock} stock's area by two hands: {a} and {area}");
}

/// The largest coordinate of the stock about the origin and its diagonal (mm).
fn extent(kind: &str, g: f64) -> (f64, f64) {
    match kind {
        "Block" => (12. * g, 1120_f64.sqrt() * g),
        _ => (40. * g, 11600_f64.sqrt() * g),
    }
}

fn moved(p: FacePick, place: V3) -> FacePick {
    FacePick { point: [0, 1, 2].map(|k| p.point[k] + place[k]), ..p }
}

/// The recipe and its hand figures: the Shell of the stock placed at `place`, or with `after`
/// the Shell placed there.
fn case(kind: &str, n: usize, t: f64, g: f64, place: V3, after: bool) -> (Solid, Option<Hand>) {
    let (shell, hand) = if matches!(kind, "draft" | "edge") {
        let c = 10. * g;
        let shell = stocks::make(kind, t, c, n, g);
        let hand = if kind == "draft" {
            Some(draft(g, t, n, place))
        } else {
            prism(kind, g).0.hand(t, n, place).inspect(|h| agree("bevelled", g, [h.figures[0], h.figures[1]], hand::figures(kind, g, t, c, n)))
        };
        (shell, hand)
    } else {
        let (p, size) = prism(kind, g);
        (p.solid(t, n, size), p.hand(t, n, place))
    };
    if place == [0.; 3] {
        return (shell, hand);
    }
    let placed = |solid| Solid::Placed { solid: Box::new(solid), position: place, rotation: [0.; 3] };
    if after {
        return (placed(shell), hand);
    }
    let Solid::Shell { solid, thickness, open } = shell else { unreachable!() };
    (Solid::Shell { solid: Box::new(placed(*solid)), thickness, open: open.into_iter().map(|p| moved(p, place)).collect() }, hand)
}

/// What is wrong with one built row, against its hand figures.
fn misses(m: &Mesh, hand: &Hand, t: f64) -> Vec<String> {
    println!("HAND\t{}\t{}",hand.figures[0],hand.figures[1]);
    let mut bad = vec![];
    let (v, a) = (m.shown_volume(0.), m.shown_area(0.));
    let (c, e) = m.shown_centre(0.);
    for (j, (value, error)) in [(v.value, v.error), (a.value, a.error), (c[0], e), (c[1], e), (c[2], e)].into_iter().enumerate() {
        let truth = hand.figures[j];
        let step = shown_step(error);
        let written = format!("{:.3}", rounded_within(value, error)).parse::<f64>().unwrap();
        let name = ["volume", "area", "centre X", "centre Y", "centre Z"][j];
        if !((written - truth).abs() <= step + 1e-9) {
            bad.push(format!("{name} written {written} vs {truth} step {step} (raw {value}, error {error})"));
        }
        // A coordinate is never written finer than the doubles at its place are apart.
        let apart = f64::from_bits(value.abs().to_bits() + 1) - value.abs();
        if j >= 2 && step < apart {
            bad.push(format!("{name} written to {step} where the doubles are {apart} apart"));
        }
    }
    // A face stands on a plane of its direction to the rounding of the coordinates at its
    // place, or within the doubt its size is written with (a bevel's blend on the mesh route
    // moves the stock's own caps, 2e-11 of its size, and says so), and every plane further
    // than that from the others carries a face.
    let mut carried = vec![false; hand.planes.len()];
    let mut far: f64 = 0.;
    for (_, tri) in m.face_triangles() {
        far = tri.iter().flatten().fold(far, |f, x| f.max(x.abs()));
    }
    let doubt = m.shown_size(0.).iter().fold(0., |d: f64, s| d.max(s.error));
    let slack = 8. * f64::EPSILON * far + doubt;
    for (_, [a, b, c]) in m.face_triangles() {
        let [u, w] = [[0, 1, 2].map(|i| b[i] - a[i]), [0, 1, 2].map(|i| c[i] - a[i])];
        let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
        let length = n.iter().map(|x| x * x).sum::<f64>().sqrt();
        // A fan can leave a triangle of no area along an edge: it stands on no plane.
        if length == 0. {
            continue;
        }
        let on = |(normal, offset): &(V3, f64)| dot(*normal, n) > 0.999 * length && [a, b, c].iter().all(|p| (dot(*normal, *p) - offset).abs() <= slack);
        match hand.planes.iter().position(on) {
            Some(k) => carried[k] = true,
            None => {
                let near = hand.planes.iter().map(|(normal, offset)| {
                    let along = dot(*normal, n) / length;
                    let off = [a, b, c].iter().map(|p| (dot(*normal, *p) - offset).abs()).fold(0., f64::max);
                    (along, off)
                }).filter(|x| x.0 > 0.5).collect::<Vec<_>>();
                bad.push(format!("a face at {a:?} {b:?} {c:?} is on no side: normal {:?} slack {slack} near {near:?}", n.map(|x| x / length)))
            }
        }
    }
    if t > 10. * slack && carried.contains(&false) {
        bad.push(format!("sides without a face: {:?}", hand.planes.iter().zip(&carried).filter(|p| !p.1).map(|p| p.0).collect::<Vec<_>>()));
    }
    bad
}

/// The cut's two refusals.
fn refusal(t: f64, message: &str) -> bool {
    message == format!("The body could not be hollowed with {t} mm walls. Try a thinner wall.")
        || message == "The shell did not leave the requested walls and cavity. Try another thickness."
}

/// The exact route is asked with the last allowance (N-638); the mesh route answers at once.
fn ask(engine: fn() -> MeshEngine, solid: &Solid) -> Result<std::sync::Arc<Mesh>, solid_engine::BuildError> {
    engine().logged(solid, Duration::from_secs(120))
}

fn openings(kind: &str) -> &'static [usize] {
    if matches!(kind, "draft" | "edge") { &[1, 2] } else { &[1, 2, 3] }
}

fn rows(engine: fn() -> MeshEngine, scales: &[f64]) -> (usize, usize, Vec<String>) {
    let (mut built, mut refused, mut bad) = (0, 0, vec![]);
    for kind in STOCKS {
        for &n in openings(kind) {
            for t in WALLS {
                for &g in scales {
                    for (far, sizes, towards, aside) in PLACES {
                        let length = if kind == "Block" { 1120_f64.sqrt() } else { 10400_f64.sqrt() } * g;
                        // The Block's diagonal; for the others a little under theirs (sqrt(11600) g).
                        let place = [0, 1, 2].map(|k| (far + sizes * length) * towards[k] + if k == 0 { aside * g } else { 0. });
                        let (solid, hand) = case(kind, n, t, g, place, false);
                        let hand = hand.expect("no wall vanishes in these stocks");
                        let label = format!("{kind} open {n} wall {t} scale {g} place {place:?}");
                        println!("LABEL\t{label}"); match ask(engine, &solid) {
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
                                if sizes < 1e4 || !refusal(t, &e.message) {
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
    // Every row at the origin, 3 km and 10 lengths out builds (2560 of 5760); further out a
    // wall that the doubles there cannot place to a hundredth of itself is refused.
    assert_eq!((built, refused), (4335, 1425));
}

/// From 1e4 up the exact kernel refuses the size and the flat route answers.
#[test]
fn large_flat_shells_on_the_exact_route_are_written_within_their_step() {
    let (built, refused, bad) = rows(MeshEngine::new, &SCALES[4..]);
    assert!(bad.is_empty(), "{} rows:\n{}", bad.len(), bad.join("\n"));
    assert_eq!((built, refused), (2039, 1417));
}

/// Review CW's G3: at the edge of the refusal, a wall from 0.98 to 20 times a hundred roundings
/// of the coordinates where the stock stands. Below the edge the Shell of the placed stock is
/// refused in the cut's words; above it, and wherever the Shell is built at the origin and then
/// placed there, it is written within its step, centre included: past 2.8e11 mm the centre was
/// written to 0.001 with no doubt at all, up to 199 steps out (review CW, finding 1). The exact
/// route builds the bevelled stock's Shell at the origin before it finds the placed body out of
/// its range, a few seconds a row: there it is asked only where the kernel refuses the stock's
/// size at once (scale 1e5), and its answer elsewhere is the mesh route's, which is asked.
/// Built, refused, and refused by ratio: at every scale and on both routes the 96 rows below
/// the edge, and 28 above it, in one of the cut's two sentences, as review CW's G3 found.
fn at_the_edge(exact: bool, g: f64) -> (usize, usize, [usize; 6]) {
    let engine = if exact { MeshEngine::new as fn() -> MeshEngine } else { MeshEngine::mesh_only };
    let (mut built, mut refused, mut bad) = (0, 0, vec![]);
    let mut by_ratio = [0; 6];
    for kind in STOCKS {
        let (top, size) = extent(kind, g);
        for &n in openings(kind) {
            for t in [0.05, 0.5, 5.] {
                for (r, ratio) in [0.98, 1.02, 1.2, 2., 5., 20.].into_iter().enumerate() {
                    let p = t / (ratio * 400. * f64::EPSILON) - top - size;
                    for place in [[p; 3], [-p, 0., 0.]] {
                        for after in [false, true] {
                            if after && kind == "edge" && g < 1e4 && exact {
                                continue;
                            }
                            let (solid, hand) = case(kind, n, t, g, place, after);
                            let hand = hand.expect("no wall vanishes in these stocks");
                            let label = format!("{kind} open {n} wall {t} scale {g} ratio {ratio} place {place:?} after {after}");
                            println!("LABEL\t{label}"); match ask(engine, &solid) {
                                Ok(m) => {
                                    built += 1;
                                    if ratio < 1. && !after {
                                        bad.push(format!("{label}: built below the edge"));
                                    }
                                    bad.extend(misses(&m, &hand, t).into_iter().map(|e| format!("{label}: {e}")));
                                }
                                Err(e) => {
                                    refused += 1;
                                    by_ratio[r] += 1;
                                    if after || !refusal(t, &e.message) {
                                        bad.push(format!("{label}: refused, {}", e.message));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} rows:\n{}", bad.len(), bad.join("\n"));
    (built, refused, by_ratio)
}

#[test]
fn shells_at_the_edge_of_the_refusal_on_the_mesh_route_scale_1() {
    assert_eq!(at_the_edge(false, 1.), (1028, 124, [96, 6, 6, 6, 6, 4]));
}

#[test]
fn shells_at_the_edge_of_the_refusal_on_the_mesh_route_scale_1e3() {
    assert_eq!(at_the_edge(false, 1e3), (1028, 124, [96, 6, 6, 6, 6, 4]));
}

#[test]
fn shells_at_the_edge_of_the_refusal_on_the_mesh_route_scale_1e5() {
    assert_eq!(at_the_edge(false, 1e5), (1028, 124, [96, 6, 6, 6, 6, 4]));
}

#[test]
fn shells_at_the_edge_of_the_refusal_on_the_exact_route_scale_1() {
    assert_eq!(at_the_edge(true, 1.), (956, 124, [96, 6, 6, 6, 6, 4]));
}

#[test]
fn shells_at_the_edge_of_the_refusal_on_the_exact_route_scale_1e3() {
    assert_eq!(at_the_edge(true, 1e3), (956, 124, [96, 6, 6, 6, 6, 4]));
}

#[test]
fn shells_at_the_edge_of_the_refusal_on_the_exact_route_scale_1e5() {
    assert_eq!(at_the_edge(true, 1e5), (1028, 124, [96, 6, 6, 6, 6, 4]));
}

use crate::Record as _;

mod exact_volume;
