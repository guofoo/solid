use super::cases::{Case, Shape::*};
use solid_engine::{FacePick, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Kind};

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

pub fn recipe(case: Case) -> solid_engine::Solid {
    let Case {
        shape,
        slope,
        inset,
        length,
        width,
        height,
        wall,
    } = case;
    let mut d = Document::new();
    let x = case.right();
    let mut b = match shape {
        Loft => {
            let lo = rect_sketch(&mut d, 0., [0.; 2], [160., 140.]);
            let hi = rect_sketch(&mut d, 40., [0.; 2], [144., 126.]);
            d.loft(&[lo, hi]).unwrap()
        }
        Draft => add_draft_rect(&mut d, [160., 140.], 40., slope),
        DraftCut => add_draft_rect(&mut d, [160., 140.], 40., 0.),
        Chamfer => {
            let bx = add_draft_rect(&mut d, [160., 140.], 40., 0.);
            d.chamfer(bx, 10., vec![[80., 0., 40.]]).unwrap()
        }
        _ => {
            let mut pts = [
                [-80., 0.],
                [80., 0.],
                [x, -40.],
                [if shape == Wedge { -x } else { -80. }, -40.],
            ];
            if shape == Reverse {
                pts.reverse();
            }
            let sk = poly_sketch(&mut d, Plane::Xz, [0., -70., 0.], &pts);
            d.extrude(sk, 140.).unwrap()
        }
    };
    let y = if case.half() { 35. } else { 0. };
    let right = x - inset;
    b = match shape {
        Bare => b,
        Rib => add_rib_xz(&mut d, b, 40., x - length, x, height, width),
        Cylinder => {
            let sk = d
                .add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3])
                .unwrap();
            d.sketch_add(
                sk,
                Outline::Circle {
                    center: [x - width / 2., 0.],
                    radius: width / 2.,
                },
            )
            .unwrap();
            let post = d.extrude(sk, height).unwrap();
            d.combine(CombineMode::Union, &[b, post]).unwrap()
        }
        TwoSlopes => {
            let sk = poly_sketch(
                &mut d,
                Plane::Xz,
                [0., -width / 2., 0.],
                &[
                    [x - length, -40.],
                    [x, -40.],
                    [x - 0.1 * height, -40. - height],
                    [x - length, -40. - height],
                ],
            );
            let boss = d.extrude(sk, width).unwrap();
            d.combine(CombineMode::Union, &[b, boss]).unwrap()
        }
        _ => add_boss_or_pocket(
            &mut d,
            b,
            40.,
            [right - length / 2., y],
            [length, width],
            height,
            shape == Pocket,
        ),
    };
    // Draft narrows all four sides. A triangular cut after adding the
    // step gives the same slope on just the right face.
    if shape == DraftCut {
        let sk = poly_sketch(
            &mut d,
            Plane::Xz,
            [0., -71., 0.],
            &[[80., 0.], [85., 0.], [85., -40.], [x, -40.]],
        );
        let tool = d.extrude(sk, 142.).unwrap();
        b = d.combine(CombineMode::Cut, &[b, tool]).unwrap();
    }
    if matches!(shape, MirrorX | MirrorY) {
        b = d
            .mirror_with_mode(
                b,
                if shape == MirrorX {
                    solid_engine::Plane3::Yz
                } else {
                    solid_engine::Plane3::Xz
                },
                0.,
                false,
                true,
            )
            .unwrap();
    }
    let mut picks = vec![];
    if case.open_bottom() {
        picks.push(FacePick {
            point: [0.; 3],
            normal: [0., 0., -1.],
        });
    }
    if case.open_top() {
        picks.push(FacePick {
            point: [x - length / 2., 0., 40. + height],
            normal: [0., 0., 1.],
        });
    }
    let id = d.shell_faces(b, wall, picks).unwrap();
    d.tagged_solid_of(id).unwrap()
}
