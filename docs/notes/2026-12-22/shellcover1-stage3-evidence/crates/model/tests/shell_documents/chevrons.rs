use super::*;
use solid_engine::{FacePick, Segment};
// A V with half-width a and depth h. Keep the reviewer's rounded 50-degree tip.
fn notch(deg: usize) -> (f64, f64) {
    let m = (deg as f64 * 0.5).to_radians().tan();
    if deg == 50 {
        (10., 21.445)
    } else {
        ((22. * m).min(10.), (10. / m).min(22.))
    }
}
fn chevron(angles: &[usize], scale: f64, wall: f64, n: usize) -> (Solid, (f64, f64), f64) {
    let half = 30. * angles.len() as f64;
    let mut path = vec![[-half, -30.], [half, -30.], [half, 30.]];
    let mut limit = f64::INFINITY;
    for (i, &deg) in angles.iter().enumerate() {
        let x = half - 30. - 60. * i as f64;
        let (a, h) = notch(deg);
        path.extend([[x + a, 30.], [x, 30. - h], [x - a, 30.]]);
        // Remaining horizontal shoulder = 30-a-u-u*(sec-tan).
        limit = limit.min((30. - a) / (1. + (a.hypot(h) - a) / h));
    }
    path.push([-half, 30.]);
    let t = if wall == 0. { limit * 0.999 } else { wall };
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    let pts: Vec<_> = path.into_iter().map(|p| p.map(|x| x * scale)).collect();
    d.sketch_add(
        sk,
        Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        },
    )
    .unwrap();
    let ex = d.extrude(sk, 30. * scale).unwrap();
    let open = [1., -1.]
        .into_iter()
        .take(n)
        .map(|z| FacePick {
            point: [0., -20. * scale, if z > 0. { 30. * scale } else { 0. }],
            normal: [0., 0., z],
        })
        .collect();
    let sh = d.shell_faces(ex, t * scale, open).unwrap();
    let solid = d.tagged_solid_of(sh).unwrap();
    // Subtract the notch, clipped at the bottom if the inset splits.
    let section = |u: f64| {
        let (w, h) = (2. * (half - u), 60. - 2. * u);
        let (mut area, mut perimeter) = (w * h, 2. * (w + h));
        for &deg in angles {
            let (a, b) = notch(deg);
            let slope = a / b;
            let top = a + u * (slope.hypot(1.) - slope);
            let bottom = (top - h * slope).max(0.);
            let run = (top / slope).min(h);
            area -= (top + bottom) * run;
            perimeter += 2. * (run * slope.hypot(1.) - top - bottom);
        }
        (area, perimeter)
    };
    let (a, p) = section(0.);
    let (b, q) = section(t);
    let inner = if n == 1 { 30. - t } else { 30. };
    (
        solid,
        (
            (a * 30. - b * inner) * scale.powi(3),
            (30. * p + q * inner + 2. * a - if n == 2 { 2. * b } else { 0. }) * scale.powi(2),
        ),
        t * scale,
    )
}

#[test]
fn sharp_mitres_are_material() {
    for angles in [
        &[50][..],
        &[30],
        &[40],
        &[60],
        &[70],
        &[80],
        &[90],
        &[100],
        &[110],
        &[120],
        &[40, 110],
        &[120, 60],
    ] {
        for scale in [1., 100., 10000.] {
            // Include the last intact shoulder (wall=0 in the generator)
            // where the inset stays connected and the wall is in range.
            let thin_arm = scale < 10000. && angles.iter().all(|&a| a >= 60);
            for wall in [4., 0.5, 2.].into_iter().chain(thin_arm.then_some(0.)) {
                for n in [1, 2] {
                    let (s, hand, t) = chevron(angles, scale, wall, n);
                    let name = format!("chevron {angles:?} scale={scale} t={t} openings={n}");
                    let mesh = MeshEngine::mesh_only()
                        .record(&s)
                        .unwrap_or_else(|e| panic!("{name} {}", e.message));
                    table::check(&mesh, hand, &name);
                }
            }
        }
    }
}

use crate::Record as _;
