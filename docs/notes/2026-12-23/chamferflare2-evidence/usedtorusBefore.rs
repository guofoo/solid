#![allow(dead_code)]
use solid_engine::{MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Shape};
use std::time::Duration;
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


#[test]
fn end_walls() {
 for (lean,both) in [(1.,false),(-1.,false),(1.,true),(-1.,true)] {
  let case=Case{lean,both,wall:Torus};
  let (d,id)=case.stock();
  let mut kernel=MeshEngine::new();
  let before=kernel.build_within(&d.tagged_solid_of(id).unwrap(),Duration::from_secs(120)).unwrap();
  let at=[if both {0.}else{50.-case.length(0.,0.)/2.},-20.,20.];
  let e=before.edge_at(at).unwrap();
  for &op in FINISHES {
   for &s in SIZES {
    let mut p=d.save_snapshot().into_document();
    let last=match op {
      Chamfer=>p.chamfer(id,s,vec![at]),
      Fillet=>p.fillet(id,s,vec![at]),
    }.unwrap();
    p.set_pick_names(last,vec![before.edge_name(e as usize)]);
    let m=kernel.build_within(&p.tagged_solid_of(last).unwrap(),Duration::from_secs(120)).unwrap();
    let v=m.shown_volume(p.sketch_miss(last));let a=m.shown_area(p.sketch_miss(last));
    println!("\nDATA\t{lean}\t{both}\t{op:?}\t{s}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",case.hand(op,s),before.volume-m.volume,v.value,v.error,a.value,a.error,m.volume,m.area,m.exact,m.approximation_reason().unwrap_or("-"));
   }
  }
 }
}
