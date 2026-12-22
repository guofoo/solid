//! A straight top edge of an Extrude ends on a cut. How far does a finish run?
//! Compare the settled volume change with the corner integrated up to the wall.
//! N-319 keeps an exact bevel where its plane ends at a conical or toroidal cut.
//! "Silent" means no row failure or changed-end notice. The approximation
//! reason, when present, is recorded separately. No window is involved.
#[path = "../../engine/tests/support/answer.rs"]
mod answer;
use solid_engine::{DisplayWorker, Job, Mesh, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Shape};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

#[derive(Debug, Copy, Clone, PartialEq)]
enum Wall {
    Upright,
    Taper,
    Circle,
    Loft,
    Cone,
    Revolve,
    Sphere,
    Torus,
    TorusArc,
    Tilt,
}
use Wall::*;

const WALLS: &[Wall] = &[Upright, Taper, Circle, Loft, Cone, Revolve, Sphere, Torus, TorusArc, Tilt];

#[derive(Debug, Copy, Clone, PartialEq)]
enum Finish {
    Chamfer,
    Fillet,
}
use Finish::*;
const FINISHES: &[Finish] = &[Chamfer, Fillet];
const SIZES: &[f64] = &[0.5, 1., 2.];

// Cut the front of 100 x 40 x 20 stock, on y=-20. The right piece runs
// to x=50. With cuts at x=±25 use the piece between the two cuts.
// lean=1 widens the notch as we descend from z=20, -1 reverses it.
#[derive(Clone, Copy, Debug)]
struct Case {
    wall: Wall,
    lean: f64,
    both: bool,
}

impl Case {
    // The original Loft runs from r6 at z=-5 to r4.5 at z=25.
    fn radius(self, w: f64) -> f64 {
        4.75 + self.lean * w / 20.
    }

    // u in from front, w below top. Offset of the cut from its centre toward the edge.
    fn offset(self, u: f64, w: f64) -> f64 {
        let chord = |r: f64| (r * r - u * u).sqrt();
        match self.wall {
            Upright => 5.,
            Taper => self.radius(w),
            Circle => chord(5.),
            Loft | Cone | Revolve => chord(self.radius(w)),
            Sphere => chord((36. - (self.lean - w).powi(2)).sqrt()),
            Torus | TorusArc => chord(12. + (25. - (self.lean - w).powi(2)).sqrt()),
            // Tilt in xz by atan(1/20). The horizontal section stretches
            // in x by sec(tilt), its centre moves by w tan(tilt).
            Tilt => chord(5.) * (1. + (self.lean / 20.).powi(2)).sqrt() + self.lean * w / 20.,
        }
    }

    fn length(self, u: f64, w: f64) -> f64 {
        50. - self.offset(u, w) * if self.both { 2. } else { 1. }
    }

    fn tool(self, d: &mut Document, x: f64, side: f64) -> ItemId {
        let center = [x, -20.];
        let section = |d: &mut Document, z, outline| {
            let sk = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
            d.sketch_add(sk, outline).unwrap();
            sk
        };
        let (a, b) = (self.radius(25.), self.radius(-5.));
        let add = |d: &mut Document, shape: Shape| {
            let id = d.add(shape.kind());
            d.set_shape(id, shape);
            id
        };
        let mut z = 10.;
        let mut turn = 0.;
        let id = match self.wall {
            Upright | Circle => {
                let outline = if self.wall == Upright {
                    Outline::Rect { center, size: [10., 10.] }
                } else {
                    Outline::Circle { center, radius: 5. }
                };
                let sk = section(d, 0., outline);
                return d.extrude(sk, 40.).unwrap();
            }
            Taper | Loft => {
                let [bottom, top] = [(-5., a), (25., b)].map(|(z, radius)| {
                    section(
                        d,
                        z,
                        if self.wall == Taper {
                            Outline::Rect { center, size: [2. * radius, 10.] }
                        } else {
                            Outline::Circle { center, radius }
                        },
                    )
                });
                return d.loft(&[bottom, top]).unwrap();
            }
            Cone => add(d, Shape::Cone { radius: a, top_radius: b, height: 30. }),
            Tilt => {
                z = 20.;
                turn = (-side * self.lean / 20.).atan().to_degrees();
                add(d, Shape::Cylinder { radius: 5., height: 60. })
            }
            Revolve | Sphere | Torus | TorusArc => {
                let outline = match self.wall {
                    Revolve => Outline::Path {
                        start: [0., -15.],
                        segments: [[a, -15.], [b, 15.], [0., 15.]].map(|to| Segment::Line { to }).into(),
                    },
                    Sphere => {
                        z = 20. - self.lean;
                        Outline::Path {
                            start: [0., -6.],
                            segments: vec![Segment::Arc { through: [6., 0.], to: [0., 6.] }],
                        }
                    }
                    // Same outer wall as the full torus. Revolving a closed
                    // half-disk takes the arc to the exact kernel. Its inner
                    // cylinder is far from the edge being finished.
                    TorusArc => {
                        z = 20. - self.lean;
                        Outline::Path {
                            start: [12., -5.],
                            segments: vec![Segment::Arc { through: [17., 0.], to: [12., 5.] }],
                        }
                    }
                    _ => {
                        z = 20. - self.lean;
                        Outline::Circle { center: [12., 0.], radius: 5. }
                    }
                };
                let sk = d.add_sketch(Plane::Xy);
                d.sketch_add(sk, outline).unwrap();
                d.revolve(sk, 360.).unwrap()
            }
        };
        d.set_position(id, [x, -20., z]);
        d.set_rotation(id, [90., turn, 0.]);
        id
    }

    fn stock(self) -> (Document, ItemId) {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
        let mut id = d.extrude(sk, 20.).unwrap();
        let tools: &[(f64, f64)] = if self.both { &[(-25., 1.), (25., -1.)] } else { &[(0., 1.)] };
        for &(x, side) in tools {
            let tool = self.tool(&mut d, x, side);
            id = d.combine(CombineMode::Cut, &[id, tool]).unwrap();
        }
        (d, id)
    }

    // Simpson twice. At each point (u,w) of the removed section,
    // integrate the material length from the wall to the opposite end.
    fn hand(self, finish: Finish, s: f64) -> f64 {
        // For the round use u=s(1-cos(t)) so the integrand is smooth at u=0.
        let end = if finish == Chamfer { s } else { std::f64::consts::FRAC_PI_2 };
        integral(end, |t| {
            let (u, depth, jac) = match finish {
                Chamfer => (t, s - t, 1.),
                Fillet => (s * (1. - t.cos()), s * (1. - t.sin()), s * t.sin()),
            };
            jac * integral(depth, |w| self.length(u, w))
        })
    }
}

// Composite Simpson quadrature on [0,end].
fn integral(end: f64, f: impl Fn(f64) -> f64) -> f64 {
    let n = 200;
    let h = end / n as f64;
    (0..=n)
        .map(|i| {
            let weight = if i == 0 || i == n {
                1.
            } else if i % 2 == 1 {
                4.
            } else {
                2.
            };
            weight * f(h * i as f64)
        })
        .sum::<f64>()
        * h
        / 3.
}

// Share the worker's input cache across the six finishes of this stock.
// Use only its final reply, even when a preview has already arrived.
fn builder() -> impl FnMut(&Document, ItemId) -> Result<Arc<Mesh>, String> {
    let (send, wake) = mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = send.send(());
    });
    let mut revision = 0;
    move |d, id| {
        revision += 1;
        worker.submit(Job { revision, bodies: vec![(id, d.tagged_solid_of(id).unwrap())] });
        let deadline = Instant::now() + Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
        loop {
            while let Some((mut reply, done)) = worker.poll() {
                if done {
                    assert_eq!(reply.revision, revision);
                    let result = reply.bodies.pop().unwrap().1;
                    answer::display(&worker, &result);
                    return result.map_err(|e| e.message);
                }
            }
            if let Some(e) = worker.take_failure() {
                panic!("worker stopped: {e}")
            }
            wake.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("waiting for final edge finish build");
        }
    }
}

impl Case {
    fn label(self) -> String {
        let wall = match self.wall {
            Upright => "upright plane",
            Circle => "upright cylinder",
            Taper => "tapered Loft",
            Loft => "conical Loft",
            Cone => "Shapes Cone",
            Revolve => "revolved cone",
            Sphere => "sphere",
            Torus => "torus (circle)",
            TorusArc => "torus (arc)",
            Tilt => "tilted cylinder",
        };
        if matches!(self.wall, Upright | Circle) {
            return wall.into();
        }
        let direction = if self.lean > 0. { "widens below" } else { "narrows below" };
        let ends = if self.both { "both ends" } else { "one end" };
        format!("{wall}, {direction}, {ends}")
    }
}

// A private copy of the document per finish, with the name captured on the
// unfinished edge (or just its point if the input has no names).
fn finishes(c: Case, sizes: &[f64], mut check: impl FnMut(&Mesh, &Mesh, Finish, f64, f64)) {
    let label = c.label();
    let (d, stock) = c.stock();
    let mut build = builder();
    let before = build(&d, stock).unwrap_or_else(|why| panic!("{label}: {why}"));
    assert_eq!(before.exact, c.wall != Torus, "{label}: {:?}", before.approximation_reason());
    // A revolved circle is tessellated before the cut. Its chord meets the
    // top inside the circle. Use the analytic intersection for the hand
    // integral even when the picked segment is a little longer.
    let length_tolerance = if before.exact { 1e-5 } else { 0.01 };
    let length = c.length(0., 0.);
    let at = [if c.both { 0. } else { 50. - length / 2. }, -20., 20.];
    let edge = before.edge_at(at).unwrap_or_else(|| panic!("{label}: no edge at {at:?}")) as usize;
    let picked = &before.edge_info[edge];
    assert!(
        (picked.length - length).abs() < length_tolerance,
        "{label}: expected {length}, found {picked:?}"
    );
    for &finish in FINISHES {
        for &s in sizes {
            let asked = format!("{label} | {finish:?} {s}");
            let mut part = d.save_snapshot().into_document();
            let id = match finish {
                Chamfer => part.chamfer(stock, s, vec![at]),
                Fillet => part.fillet(stock, s, vec![at]),
            }
            .unwrap();
            part.set_pick_names(id, vec![before.edge_name(edge)]);
            let hand = c.hand(finish, s);
            let m = build(&part, id).unwrap_or_else(|why| panic!("{asked}: {why}"));
            check(&before, &m, finish, s, hand);
        }
    }
}

fn rows(c: Case, record: &mut String, differs: &mut Vec<String>) {
    use std::fmt::Write;
    finishes(c, SIZES, |before, m, finish, s, hand| {
        let asked = format!("{} | {finish:?} {s}", c.label());
        let built = before.volume - m.volume;
        let delta = built - hand;
        assert!(delta.is_finite(), "{asked}");
        if delta.abs() > 1e-3 {
            differs.push(asked.clone());
        }
        let delta = if delta.abs() < 0.5e-6 { 0. } else { delta };
        let status = if m.exact {
            "exact".into()
        } else {
            format!("approximate ({})", m.approximation_reason().unwrap())
        };
        let words = if m.unheld_ends.is_empty() { "silent" } else { "said" };
        writeln!(record, "{asked} | {built:.6} | {hand:.6} | {delta:+.6} | {status} | {words}").unwrap();
    });
}

#[test]
fn one_millimetre_at_the_conical_loft() {
    let c = Case { wall: Loft, lean: 1., both: false };
    finishes(c, &[1.], |before, m, finish, s, hand| {
        let removed = before.volume - m.volume;
        println!(
            "{finish:?} removed {removed:.9}, by hand {hand:.9}, exact={}, {:?}",
            m.exact,
            m.approximation_reason()
        );
        assert!(m.unheld_ends.is_empty());
        assert!(m.exact && (removed - hand).abs() <= 1e-3);
        if finish == Chamfer {
            bevel(before, m, c, s);
        }
    });
}

// Hold the end independently of the volume. The top rail reaches sqrt(4.75²-1)
// at the cone. The other end still meets the right face of the block.
fn bevel(before: &Mesh, m: &Mesh, c: Case, s: f64) {
    let area = 2f64.sqrt() * integral(s, |u| c.length(u, s - u));
    let bounds = |face: usize| {
        m.face_triangles()
            .filter(|t| t.0 == face as u32)
            .flat_map(|t| t.1)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])))
    };
    let mut bevels =
        m.face_info.iter().enumerate().filter(|(_, f)| f.normal.is_some_and(|n| n[1] < -0.7 && n[2] > 0.7));
    let (face, bevel) = bevels.next().expect("the 45 degree bevel");
    assert!(bevels.next().is_none());
    let (lo, hi) = bounds(face);
    let start = c.offset(s, 0.);
    println!("bevel x={lo:.9}..{hi:.9}, expected {start:.9}..50, area {:.9} vs {area:.9}", bevel.area);
    assert_eq!((before.face_info.len(), m.face_info.len()), (8, 9));
    assert!((lo - start).abs() < 1e-6 && (hi - 50.).abs() < 1e-6);
    assert!((bevel.area - area).abs() < 1e-6);
    // The only plane facing +X is the block's right end. A truncated
    // bevel would also have a flat cap at the original end of the edge.
    let right: Vec<_> = m.face_info.iter().filter(|f| f.normal.is_some_and(|n| n[0] > 0.999999)).collect();
    assert_eq!(right.len(), 1);
    assert!((right[0].area - (40. * 20. - s * s / 2.)).abs() < 1e-6);
}

// A revolved circle starts as triangles. Both its wall and its finish are
// faceted (N-088). Compare in both directions so improvements show up too.
const DIFFERS: &[&str] = &[
    "torus (circle), widens below, one end | Chamfer 1",
    "torus (circle), widens below, one end | Chamfer 2",
    "torus (circle), widens below, one end | Fillet 0.5",
    "torus (circle), widens below, one end | Fillet 1",
    "torus (circle), widens below, one end | Fillet 2",
    "torus (circle), narrows below, one end | Chamfer 0.5",
    "torus (circle), narrows below, one end | Chamfer 1",
    "torus (circle), narrows below, one end | Chamfer 2",
    "torus (circle), narrows below, one end | Fillet 0.5",
    "torus (circle), narrows below, one end | Fillet 1",
    "torus (circle), narrows below, one end | Fillet 2",
    "torus (circle), widens below, both ends | Chamfer 0.5",
    "torus (circle), widens below, both ends | Chamfer 1",
    "torus (circle), widens below, both ends | Chamfer 2",
    "torus (circle), widens below, both ends | Fillet 0.5",
    "torus (circle), widens below, both ends | Fillet 1",
    "torus (circle), widens below, both ends | Fillet 2",
    "torus (circle), narrows below, both ends | Chamfer 0.5",
    "torus (circle), narrows below, both ends | Chamfer 1",
    "torus (circle), narrows below, both ends | Chamfer 2",
    "torus (circle), narrows below, both ends | Fillet 0.5",
    "torus (circle), narrows below, both ends | Fillet 1",
    "torus (circle), narrows below, both ends | Fillet 2",
];

#[test]
fn finishes_up_to_a_wall() {
    let mut record =
        String::from("wall | finish mm | removed mm3 | by hand | built minus hand | result | row\n");
    let mut differs = vec![];
    for &wall in WALLS {
        let variants: &[(f64, bool)] = if matches!(wall, Loft | Torus | TorusArc) {
            &[(1., false), (-1., false), (1., true), (-1., true)]
        } else {
            &[(1., false)]
        };
        for &(lean, both) in variants {
            rows(Case { wall, lean, both }, &mut record, &mut differs);
        }
    }
    println!("{record}");
    assert_eq!(differs, DIFFERS, "a finish now meets its hand figure or another misses it");
    assert_eq!(record, include_str!("chamferend/cells.txt"));
}
