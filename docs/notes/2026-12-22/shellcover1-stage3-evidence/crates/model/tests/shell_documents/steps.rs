//! A remote slope must not bevel the wall where a step meets the shoulder.
use solid_engine::{FacePick, MeshEngine, Plane, Segment, Solid};
use solid_model::{CombineMode, Document, ItemId, Kind};
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
enum Stock {
    Inward,
    Outward,
    Loft,
    Chamfer,
    FineChamfer,
}
#[derive(Clone, Copy, Debug)]
enum Step {
    RibXZ,
    RibYZ,
    Boss,
    Pocket,
}
use Step::*;
use Stock::*;

impl Stock {
    fn bevel(self) -> f64 {
        match self {
            Chamfer => 8.,
            FineChamfer => 1.,
            _ => 0.,
        }
    }
}

fn rectangle(d: &mut Document, z: f64, size: [f64; 2]) -> ItemId {
    let sketch = d
        .add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3])
        .unwrap();
    d.sketch_centre_rectangle(sketch, [0.; 2], size, None, false, &[])
        .unwrap();
    sketch
}

fn document(stock: Stock, step: Step, t: f64, both: bool) -> Solid {
    let mut d = Document::new();
    let base = match stock {
        Chamfer | FineChamfer => {
            let b = super::stock(
                &mut d,
                Solid::Box {
                    size: [80., 60., 40.],
                },
            )
            .unwrap();
            d.chamfer(b, stock.bevel(), vec![[40., 30., 0.]]).unwrap()
        }
        Loft => {
            let a = rectangle(&mut d, 0., [80., 60.]);
            let b = rectangle(&mut d, 40., [72., 54.]);
            d.loft(&[a, b]).unwrap()
        }
        Inward | Outward => {
            let sk = rectangle(&mut d, 0., [80., 60.]);
            let b = d.extrude(sk, 40.).unwrap();
            let k = if matches!(stock, Inward) {
                0.03_f64
            } else {
                -0.03
            };
            d.set_extrude_draft(b, k.atan().to_degrees()).unwrap();
            b
        }
    };
    let z = if matches!(stock, Chamfer | FineChamfer) {
        20.
    } else {
        40.
    };
    let body = match step {
        RibXZ | RibYZ => {
            let yz = matches!(step, RibYZ);
            let sketch = d.add_sketch(if yz { Plane::Yz } else { Plane::Xz });
            let p = |u, h: f64| if yz { [-h, u] } else { [u, -h] };
            d.sketch_add_path(
                sketch,
                p(-10., z),
                &[p(-10., z + 12.), p(10., z + 12.), p(10., z)].map(|to| Segment::Line { to }),
                &[],
            )
            .unwrap();
            d.commit_built_section(
                d.revision(),
                &Kind::Rib {
                    source: base,
                    sketch,
                    thickness: 12.,
                    flipped: false,
                },
            )
            .unwrap()
        }
        Boss | Pocket => {
            let sk = rectangle(&mut d, z, [24., 16.]);
            let (mode, height) = if matches!(step, Pocket) {
                (CombineMode::Cut, -12.)
            } else {
                (CombineMode::Union, 12.)
            };
            let tool = d.extrude(sk, height).unwrap();
            d.combine(mode, &[base, tool]).unwrap()
        }
    };
    let mut faces = vec![FacePick {
        point: [0., 0., z - 40.],
        normal: [0., 0., -1.],
    }];
    if both {
        faces.push(FacePick {
            point: if matches!(step, Pocket) {
                [24., 0., z]
            } else {
                [0., 0., z + 12.]
            },
            normal: [0., 0., 1.],
        });
    }
    let sh = d.shell_faces(body, t, faces).unwrap();
    d.tagged_solid_of(sh).unwrap()
}

// Closed outer or inner skin. Integrate each quadratic section by the
// prismoidal rule and sum the side trapezoids. The bottom is always open.
// Opening the shoulder of a pocket opens the annulus around its floor.
fn skin(stock: Stock, step: Step, u: f64, both: bool) -> (f64, f64, f64) {
    let k: f64 = match stock {
        Inward => 0.03,
        Outward => -0.03,
        Loft => 0.1,
        Chamfer | FineChamfer => 0.,
    };
    let ky = if matches!(stock, Loft) { 0.075 } else { k };
    let (sx, sy) = (k.hypot(1.), ky.hypot(1.));
    // The bevel can disappear on the inset even though the step survives.
    let c = (stock.bevel() - (2. - 2_f64.sqrt()) * u).max(0.);
    let pocket = matches!(step, Pocket);
    let h = if pocket && both { 40. } else { 40. - u };
    let section = |z| {
        let x = 80. - 2. * (sx * u + k * z);
        let y = 60. - 2. * (sy * u + ky * z);
        (
            x * y - c * c / 2.,
            2. * (x * sy + y * sx) - (2. - 2_f64.sqrt()) * c,
        )
    };
    let bottom = section(0.).0;
    let (mid, slanted_perimeter) = section(h / 2.);
    let top = section(h).0;
    let (x, y) = match step {
        RibXZ | RibYZ => (20., 12.),
        Boss | Pocket => (24., 16.),
    };
    let sign = if pocket { -1. } else { 1. };
    let (w, l) = (x - sign * 2. * u, y - sign * 2. * u);
    let depth = if both { 12. + u } else { 12. };
    let v = h * (bottom + 4. * mid + top) / 6. + sign * w * l * depth;
    let a = bottom + top + h * slanted_perimeter + 2. * (w + l) * depth;
    let mouth = if !both {
        0.
    } else if pocket {
        top - w * l
    } else {
        w * l
    };
    (v, a, bottom + mouth)
}

#[test]
fn step_walls_meet_the_shoulder_at_their_own_planes() {
    for stock in [Inward, Outward, Loft, Chamfer, FineChamfer] {
        for step in [RibXZ, RibYZ, Boss, Pocket] {
            for t in [0.05, 0.5, 1., 2., 5.] {
                for both in [false, true] {
                    let recipe = document(stock, step, t, both);
                    let (v, a, _) = skin(stock, step, 0., both);
                    let (iv, ia, open) = skin(stock, step, t, both);
                    let expected = (v - iv, a + ia - 2. * open);
                    for (route, mut e) in [
                        MeshEngine::new(),
                        MeshEngine::for_command(),
                        MeshEngine::mesh_only(),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let case = format!("{stock:?} {step:?} wall={t} both={both} route={route}");
                        let mesh = e
                            .logged(&recipe, Duration::from_secs(120))
                            .unwrap_or_else(|err| panic!("{case} {}", err.message));
                        super::table::check(&mesh, expected, &case);
                    }
                }
            }
        }
    }
}

use crate::Record as _;
