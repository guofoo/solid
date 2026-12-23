use super::*;
pub(super) fn profile(v: Vec<[f64; 2]>) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: v[0],
            segments: v[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}
pub fn make(k: &str, t: f64, c: f64, n: usize, g: f64) -> Solid {
    let (x, y, z) = (40. * g, 30. * g, 20. * g);
    let shape = match k {
        "lipR" => "lip",
        "oct" => "eight",
        other => other,
    };
    let mut open = vec![
        FacePick {
            point: [0., -y, 0.],
            normal: [0., -1., 0.],
        },
        FacePick {
            point: [0., y, 0.],
            normal: [0., 1., 0.],
        },
    ];
    let bx = Solid::Box {
        size: [2. * x, 2. * y, 2. * z],
    };
    let stock = if matches!(
        shape,
        "L" | "T" | "draft" | "six" | "eight" | "cut" | "edge" | "wedge"
    ) {
        open = vec![
            FacePick {
                point: [-x / 2., 0., -z],
                normal: [0., 0., -1.],
            },
            FacePick {
                point: [-x / 2., 0., z],
                normal: [0., 0., 1.],
            },
        ];
        let extr = |v, h| Solid::Extrude {
            profile: profile(v),
            plane: Plane::Xy,
            height: h,
            both: true,
        };
        match shape {
            "edge" => Solid::Chamfer {
                solid: Box::new(bx),
                size: c,
                edges: vec![[x, y, 0.]],
            },
            "wedge" => Solid::Chamfer {
                solid: Box::new(extr(vec![[-x, -y], [x, -y], [0., y]], 2. * z)),
                size: c,
                edges: vec![[x, -y, 0.]],
            },
            "six" => extr(
                vec![
                    [-x, -y],
                    [x, -y],
                    [x, y - c],
                    [x - c, y],
                    [-x + c, y],
                    [-x, y - c],
                ],
                2. * z,
            ),
            "eight" => extr(
                vec![
                    [-x + c, -y],
                    [x - c, -y],
                    [x, -y + c],
                    [x, y - c],
                    [x - c, y],
                    [-x + c, y],
                    [-x, y - c],
                    [-x, -y + c],
                ],
                2. * z,
            ),
            "cut" => Solid::Boolean {
                mode: BoolMode::Difference,
                a: Box::new(bx),
                tools: vec![extr(
                    vec![[x - 2. * c, y + c], [x + c, y - 2. * c], [x + c, y + c]],
                    3. * z,
                )],
            },
            "draft" => {
                open[0].point = [0.; 3];
                open[1].point = [0., 0., 2. * z];
                Solid::DraftedExtrude {
                    profile: Profile {
                        outlines: vec![Outline::Rect {
                            center: [0., 0.],
                            size: [2. * x, 2. * y],
                        }],
                    },
                    plane: Plane::Xy,
                    height: 2. * z,
                    both: false,
                    draft: (c / (2. * z)).atan().to_degrees(),
                }
            }
            _ => {
                let (a, b) = if shape == "T" {
                    (-c / 2., c / 2.)
                } else {
                    (-y, -y + c)
                };
                let mut v = vec![[-x, -y]];
                if a > -y {
                    v.extend([[0., -y], [0., a]])
                }
                v.extend([[x, a], [x, b], [0., b], [0., y], [-x, y]]);
                extr(v, 2. * z)
            }
        }
    } else {
        let edges = if shape == "vert" {
            vec![[x, 0., z], [x, 0., -z], [-x, 0., z], [-x, 0., -z]]
        } else {
            let h = if shape == "lip" { -y } else { y };
            if h > 0. {
                open[1] = FacePick {
                    point: [0., 0., z],
                    normal: [0., 0., 1.],
                }
            }
            let mut e = vec![[x, h, 0.], [0., h, -z], [-x, h, 0.], [0., h, z]];
            if shape == "opp" {
                e.swap(1, 2)
            }
            if shape == "top" {
                e.swap(1, 2);
                e.swap(2, 3)
            }
            e.truncate(match shape {
                "one" => 1,
                "adj" | "opp" => 2,
                "three" => 3,
                _ => 4,
            });
            e
        };
        if k.ends_with("R") {
            Solid::Fillet {
                solid: Box::new(bx),
                radius: c,
                edges,
            }
        } else {
            Solid::Chamfer {
                solid: Box::new(bx),
                size: c,
                edges,
            }
        }
    };
    Solid::Shell {
        solid: Box::new(stock),
        thickness: t,
        open: open[..n].to_vec(),
    }
}
