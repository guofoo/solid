use super::cases::{Case, Step, StepKind::*, Stock::*};
use solid_engine::{FacePick, Outline, Plane, Segment, Solid};
use solid_model::{CombineMode, Document, ItemId, Kind, Shape, ShapeKind};
fn rect_sketch(d: &mut Document, z: f64, center: [f64; 2], size: [f64; 2]) -> ItemId {
    let sk = d
        .add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3])
        .unwrap();
    d.sketch_centre_rectangle(sk, center, size, None, false, &[])
        .unwrap();
    sk
}

fn poly_sketch(d: &mut Document, plane: Plane, pos: [f64; 3], pts: &[[f64; 2]]) -> ItemId {
    let sk = d.add_sketch_placed(plane, pos, [0.; 3]).unwrap();
    d.sketch_add(
        sk,
        Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        },
    )
    .unwrap();
    sk
}

fn add_draft_rect(d: &mut Document, size: [f64; 2], h: f64, k: f64) -> ItemId {
    let sk = rect_sketch(d, 0., [0., 0.], size);
    let b = d.extrude(sk, h).unwrap();
    if k != 0. {
        d.set_extrude_draft(b, k.atan().to_degrees()).unwrap();
    }
    b
}

fn add_rib_xz(
    d: &mut Document,
    base: ItemId,
    z: f64,
    x0: f64,
    x1: f64,
    h: f64,
    thick: f64,
) -> ItemId {
    let sk = d.add_sketch(Plane::Xz);
    let p = |u, hh: f64| [u, -hh];
    d.sketch_add_path(
        sk,
        p(x0, z),
        &[p(x0, z + h), p(x1, z + h), p(x1, z)].map(|to| Segment::Line { to }),
        &[],
    )
    .unwrap();
    d.commit_built_section(
        d.revision(),
        &Kind::Rib {
            source: base,
            sketch: sk,
            thickness: thick,
            flipped: false,
        },
    )
    .unwrap()
}

fn add_boss_or_pocket(
    d: &mut Document,
    base: ItemId,
    z: f64,
    center: [f64; 2],
    size: [f64; 2],
    height: f64,
    cut: bool,
) -> ItemId {
    let sk = rect_sketch(d, z, center, size);
    let tool = d.extrude(sk, if cut { -height } else { height }).unwrap();
    d.combine(
        if cut {
            CombineMode::Cut
        } else {
            CombineMode::Union
        },
        &[base, tool],
    )
    .unwrap()
}
fn add_box(d: &mut Document, size: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(
        b,
        Shape::Box {
            width: size[0],
            height: size[1],
            depth: size[2],
        },
    );
    d.set_position(b, [0.; 3]);
    b
}

fn pyramid(d: &mut Document) -> ItemId {
    let sk = rect_sketch(d, 0., [0., 0.], [40., 40.]);
    let mut body = d.extrude(sk, 20.).unwrap();
    for (plane, pos) in [(Plane::Xz, [0., -25., 0.]), (Plane::Yz, [-25., 0., 0.])] {
        for sign in [1., -1.] {
            let mut pts = [
                [sign * 20., 0.],
                [sign * 25., 0.],
                [sign * 25., -25.],
                [0., -25.],
                [0., -20.],
            ];
            if plane == Plane::Yz {
                for p in &mut pts {
                    p.swap(0, 1);
                }
            }
            if sign < 0. {
                pts.reverse();
            }
            let sk = poly_sketch(d, plane, pos, &pts);
            let tool = d.extrude(sk, 50.).unwrap();
            body = d.combine(CombineMode::Cut, &[body, tool]).unwrap();
        }
    }
    let sk = rect_sketch(d, -10., [0., 0.], [60., 60.]);
    let plinth = d.extrude(sk, 10.).unwrap();
    d.combine(CombineMode::Union, &[plinth, body]).unwrap()
}

pub fn recipe(case: &Case) -> Solid {
    let mut d = Document::new();
    let mut body = match case.stock {
        Draft(k) | Small(k) => add_draft_rect(&mut d, case.stock.base(), 40., k),
        Loft | StraightLoft => {
            let a = rect_sketch(&mut d, 0., [0., 0.], case.stock.base());
            let top = if case.stock == Loft {
                [144., 126.]
            } else {
                case.stock.base()
            };
            let b = rect_sketch(&mut d, 40., [0., 0.], top);
            d.loft(&[a, b]).unwrap()
        }
        Wedge => {
            let sk = poly_sketch(
                &mut d,
                Plane::Xz,
                [0., -70., 0.],
                &[[-80., 0.], [80., 0.], [70., -40.], [-70., -40.]],
            );
            d.extrude(sk, 140.).unwrap()
        }
        Block | Bevel => {
            let b = add_box(&mut d, [80., 60., 40.]);
            if case.stock == Bevel {
                d.chamfer(b, 1., vec![[40., 30., 0.]]).unwrap()
            } else {
                b
            }
        }
        Pyramid => pyramid(&mut d),
    };
    let bottom = match case.stock {
        Block | Bevel => -20.,
        Pyramid => -10.,
        _ => 0.,
    };
    let mut picks = vec![FacePick {
        point: [0., 0., bottom],
        normal: [0., 0., -1.],
    }];
    for (i, &Step(kind, [x, y], [w, l], h)) in case.steps.iter().enumerate() {
        let z = if kind == Island { 24. } else { bottom + 40. };
        body = if kind == Rib {
            add_rib_xz(&mut d, body, z, x - w / 2., x + w / 2., h, l)
        } else {
            add_boss_or_pocket(&mut d, body, z, [x, y], [w, l], h, kind == Pocket)
        };
        if kind == TopBevel {
            body = d.chamfer(body, 1., vec![[x + w / 2., y, z + h]]).unwrap();
        }
        if case.open && i == 0 {
            picks.push(FacePick {
                point: [x, y, z + h],
                normal: [0., 0., 1.],
            });
        }
    }
    let id = d.shell_faces(body, case.wall, picks).unwrap();
    d.tagged_solid_of(id).unwrap()
}
