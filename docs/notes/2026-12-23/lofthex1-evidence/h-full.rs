//! Shell of a convex polygon Loft, including the short wall below an open rim.
mod planes;
use solid_engine::{placement_matrix, shown_step, MeshEngine, Outline, Plane, Segment, Solid, P3};
use solid_model::Document;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Opening {
    Top,
    Bottom,
    Both,
    Side,
}
#[derive(Clone, Copy)]
struct Stock {
    n: usize,
    radii: &'static [f64],
    height: f64,
    lean: [f64; 2],
}

impl Stock {
    fn rings(self) -> Vec<Vec<P3>> {
        self.radii
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let f = i as f64 / (self.radii.len() - 1) as f64;
                (0..self.n)
                    .map(|j| {
                        let (x, y) = if self.n == 4 {
                            [(1., -0.75), (1., 0.75), (-1., 0.75), (-1., -0.75)][j]
                        } else {
                            let angle = j as f64 * std::f64::consts::TAU / self.n as f64;
                            (angle.cos(), angle.sin())
                        };
                        [
                            x * r + self.lean[0] * f,
                            y * r + self.lean[1] * f,
                            self.height * f,
                        ]
                    })
                    .collect()
            })
            .collect()
    }
    fn recipe(
        self,
        planes: &[planes::Plane],
        wall: f64,
        scale: f64,
        place: f64,
        angle: f64,
    ) -> Solid {
        let mut doc = Document::new();
        let sketch_x = if place >= 1e6 { place } else { 0. };
        let mut sections = vec![];
        for ring in self.rings() {
            let id = doc
                .add_sketch_placed(Plane::Xy, [0., 0., ring[0][2] * scale], [0.; 3])
                .unwrap();
            let point = |[x, y, _]: P3| [x * scale + sketch_x, y * scale];
            let start = point(ring[0]);
            let segments = ring[1..]
                .iter()
                .map(|&p| Segment::Line { to: point(p) })
                .collect();
            doc.sketch_add(id, Outline::Path { start, segments })
                .unwrap();
            sections.push(id);
        }
        let id = doc.loft(&sections).unwrap();
        let mut picks: Vec<_> = planes.iter().filter(|p| p.open).map(|p| p.pick).collect();
        let position = [place, 0., 0.];
        let rotation = [angle, 0., 0.];
        move_picks(&mut picks, scale, position, rotation);
        let shell = doc.shell_faces(id, wall, picks).unwrap();
        // A placement set before adding the modifier would move to the finished shell.
        doc.set_position(id, [place - sketch_x, 0., 0.]);
        doc.set_rotation(id, rotation);
        doc.tagged_solid_of(shell).unwrap()
    }
}

fn move_picks(picks: &mut [solid_engine::FacePick], scale: f64, position: P3, rotation: P3) {
    let m = placement_matrix(position, rotation);
    let rotate = |[x, y, z]: P3| m.map(|[a, b, c, _]| a * x + b * y + c * z);
    for q in picks {
        q.point = planes::add(position, rotate(q.point.map(|x| x * scale)));
        q.normal = rotate(q.normal);
    }
}

unsafe extern "C" {
    fn clock() -> i64;
}
fn check(label: String, solid: Solid, hand: [f64; 2], scale: f64) {
    eprintln!("START\t{label}");
    let start = unsafe { clock() };
    let result = MeshEngine::new().build_within(&solid, Duration::from_secs(120));
    let cpu = (unsafe { clock() } - start) as f64 / 1e6;
    let [v, a] = hand;
    match result {
        Err(e) => eprintln!("ROW\t{label}\t{cpu}\t{v}\t{a}\trefused\t{}", e.message),
        Ok(m) => {
            let readings = [m.shown_volume(0.), m.shown_area(0.)];
            let steps = readings.map(|r| shown_step(r.error));
            let written = readings.map(|r| {
                r.readable(None)
                    .map(|x| format!("{x:.3}").parse::<f64>().unwrap())
                    .unwrap_or(f64::NAN)
            });
            let raw = [m.volume, m.area];
            let good = (0..2).all(|i| (written[i] - hand[i]).abs() <= steps[i]);
            let close =
                (0..2).all(|i| (raw[i] - hand[i]).abs() < 1e-6 * scale.max(1.).powi(3 - i as i32));
            eprintln!(
                "ROW\t{label}\t{cpu}\t{v}\t{a}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{good}\t{close}",
                if m.exact { "exact" } else { "tri" },
                raw[0],
                raw[1],
                written[0],
                written[1],
                steps[0],
                steps[1]
            );
        }
    }
}

#[test]
fn review() {
    use Opening::*;
    let two = Stock {
        n: 6,
        radii: &[22., 14.],
        height: 26.,
        lean: [7., -4.],
    };
    let three = Stock {
        n: 6,
        radii: &[20., 26., 16.],
        height: 24.,
        lean: [8., 0.],
    };
    for (name, stock, wall, opening) in [
        ("two", two, 0.5, Top),
        ("two", two, 2., Both),
        ("three", three, 0.5, Top),
        ("three", three, 2., Top),
        ("three", three, 1., Bottom),
        ("three", three, 1.5, Both),
        (
            "straight2",
            Stock {
                lean: [0.; 2],
                ..two
            },
            0.5,
            Top,
        ),
        (
            "straight3",
            Stock {
                lean: [0.; 2],
                ..three
            },
            2.,
            Top,
        ),
    ] {
        let planes = planes::supports(&stock, opening);
        for place in if name == "two" && wall == 0.5 {
            vec![0., 1e6, 1e8]
        } else {
            vec![0.]
        } {
            check(
                format!("{name}/{wall}/{opening:?}/{place}"),
                stock.recipe(&planes, wall, 1., place, 0.),
                planes::figures(&planes, wall, 1.),
                1.,
            );
        }
    }
}

#[test]
fn matrix() {
    use Opening::*;
    for n in [3, 4, 5, 6] {
        for (index, radii) in [
            &[60., 60.][..],
            &[68., 48.],
            &[48., 68.],
            &[50., 82., 52.],
            if n == 3 {
                &[50., 92., 92., 50.]
            } else {
                &[50., 78., 78., 50.]
            },
        ]
        .into_iter()
        .enumerate()
        {
            for lean in [[0.; 2], [12., -6.]] {
                let stock = Stock {
                    n,
                    radii,
                    height: 75.,
                    lean,
                };
                for opening in [Top, Bottom, Both, Side] {
                    let planes = planes::supports(&stock, opening);
                    let limit = planes::near_fill(&planes);
                    for scale in [0.1, 1., 10.] {
                        for wall in [0.05, 0.5, 2., limit * scale] {
                            let hand = planes::figures(&planes, wall, scale);
                            for (place, angle) in [(0., 0.), (1000., 0.), (0., 17.)] {
                                check(
                                    format!(
                                        "{n}/{index}/{}/{opening:?}/{scale}/{wall}/{place}/{angle}",
                                        lean[0]
                                    ),
                                    stock.recipe(&planes, wall, scale, place, angle),
                                    hand,
                                    scale,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
mod controls;
