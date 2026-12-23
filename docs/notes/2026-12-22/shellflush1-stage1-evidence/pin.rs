use solid_engine::{FacePick, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId};

use std::time::Duration;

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
#[test]
fn one_split_corner() {
    let mut d = Document::new();
    let sk = poly_sketch(
        &mut d,
        Plane::Xz,
        [0., -70., 0.],
        &[[-80., 0.], [80., 0.], [70., -40.], [-80., -40.]],
    );
    let b = d.extrude(sk, 140.).unwrap();
    let b = add_boss_or_pocket(&mut d, b, 40., [-5., 35.], [150., 70.], 12., false);
    let id = d
        .shell_faces(
            b,
            0.05,
            vec![FacePick {
                point: [0.; 3],
                normal: [0., 0., -1.],
            }],
        )
        .unwrap();
    let m = MeshEngine::new()
        .build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
        .unwrap();

    let mut count = [0, 0];
    let mut tv = 0.;
    let (s, t) = (1.0_f64.hypot(0.25), 0.05);
    let bottom = [70. - (s - 0.25) * t, t, 40. - t];
    let top = [70. - t, t, 40. - (s - 1.) * t / 0.25];
    for (_, [a, b, c]) in m.face_triangles() {
        let u: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let v: [f64; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let n =
            [0, 1, 2].map(|i| u[(i + 1) % 3] * v[(i + 2) % 3] - v[(i + 1) % 3] * u[(i + 2) % 3]);
        tv += (0..3).map(|i| a[i] * n[i]).sum::<f64>() / 6.;
        for p in [a, b, c] {
            for (j, q) in [bottom, top].iter().enumerate() {
                if (0..3).all(|i| (p[i] - q[i]).abs() < 1e-6) {
                    count[j] += 1;
                }
            }
        }
    }
    eprintln!("MIN {} {} {} {tv} {count:?}", m.exact, m.volume, m.area);
    assert!(m.exact);
    assert!(
        count.iter().all(|x| *x > 0),
        "both ends of the new edge are required"
    );
    assert!((m.volume - 2500.657896599).abs() < 1e-6);
    assert!((tv - m.volume).abs() < 1e-6);
    assert!((m.area - 100056.531154391).abs() < 1e-6);
}
