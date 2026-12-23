use makepad_csg_brep::{
    boolean::api_brep::{boolean_difference, boolean_union},
    curve::curve::Curve,
    math::Vec3,
    offset::offset_executive::p2::{shell_brep_simple, OffsetOptions, ShellOptions},
    primitive::{
        api_curves::create_line_segment,
        api_primitives::{create_box, create_cylinder},
    },
    sweep::api_brep::create_linear_sweep,
    topology::{brep::p1, face},
};
use makepad_csg_brep_model::{new_kernel, query::volume_area};
use std::f64::consts::PI;

fn hand(k: f64, t: f64, r: f64) -> [f64; 2] {
    // Stock open at z=0. Drilling removes a cylinder from each skin.
    // The cylinder in the cavity grows to radius r+u. A planar strip
    // joins the deck and step on the positive y half.
    let layer = |u: f64| {
        let s = k.hypot(1.);
        let h = 40. - u;
        let w0 = 160. - (s + 1.) * u;
        let w1 = w0 - k * h;
        let z = u * (1. - (s - 1.) / k);
        let w2 = w1 - k * z;
        let depth = 140. - 2. * u;
        let end = (w0 + w1) * h / 2.;
        let raised = 70. - 2. * u;
        let step = 12. * w2 + k * z * z / 2.;
        let hole = PI * (r + u).powi(2);
        let v = end * depth + step * raised - hole * h;
        let a = 2. * (end + step)
            + depth * (w0 + w1 + (1. + s) * h)
            + raised * (w2 - w1 + 24. + (s - 1.) * z)
            + 2. * PI * (r + u) * h
            - 2. * hole;
        (v, a, w0 * depth - hole)
    };
    let (v, a, _) = layer(0.);
    let (vi, ai, m) = layer(t);
    [v - vi, a + ai - 2. * m]
}

#[test]
fn drilled_steps() {
    for slope in [0.1, 0.2, 0.25, 0.5, 1.] {
        for t in [0.05, 1.] {
            for fix in [false, true] {
                let mut k = new_kernel();
                k.fixes.offset_close_inset_loop_gaps = fix;
                let x = 80. - 40. * slope;
                let points = [(-80., 0.), (80., 0.), (x, 40.), (-80., 40.)]
                    .map(|(x, z)| Vec3::new(x, -70., z));
                let curves: Vec<Curve> = (0..4)
                    .map(|i| {
                        create_line_segment(points[i], points[(i + 1) % 4])
                            .unwrap()
                            .into()
                    })
                    .collect();
                let lines: Vec<_> = curves.iter().map(Some).collect();
                let base = create_linear_sweep(&mut k, &lines, Vec3::Y, 140., true).unwrap();
                let top = create_box(&mut k, Vec3::new(-80., 0., 40.), x + 80., 70., 12.).unwrap();
                let step = boolean_union(&mut k, base, top).unwrap();
                let hole = create_cylinder(&mut k, Vec3::new(-40., -35., -2.), 4., 44.).unwrap();
                let part = boolean_difference(&mut k, step, hole).unwrap();
                let open: Vec<_> = p1::faces(&part, None)
                    .unwrap()
                    .into_iter()
                    .filter(|&f| {
                        face::p4::vertices(&part, f, None, false, None)
                            .unwrap()
                            .into_iter()
                            .all(|v| part.vertex(v).unwrap().point.z.abs() < 1e-8)
                    })
                    .collect();
                assert_eq!(open.len(), 1);
                let [v, a] = hand(slope, t, 4.);
                let options = ShellOptions {
                    offset: OffsetOptions {
                        distance: -t,
                        extend_convex_edges: true,
                        merge_results: true,
                    },
                    ..ShellOptions::default()
                };
                match shell_brep_simple(&mut k, &part, options, &open) {
                    Ok(mut body) => {
                        let (mv, ma) = volume_area(&k, &mut body, 1e-9).unwrap();
                        let vertices = p1::vertices(&body, None).unwrap();
                        let s = slope.hypot(1.);
                        let pts = [
                            Vec3::new(x - (s - slope) * t, t, 40. - t),
                            Vec3::new(x - t, t, 40. - (s - 1.) * t / slope),
                        ];
                        let found = pts
                            .iter()
                            .filter(|q| {
                                vertices
                                    .iter()
                                    .any(|id| body.vertex(*id).unwrap().point.distance(**q) < 1e-6)
                            })
                            .count();
                        eprintln!(
                            "DRILL\t{slope}\t{t}\t{fix}\t{v}\t{a}\t{mv}\t{ma}\t{}\t{}\t{found}",
                            mv - v,
                            ma - a
                        );
                    }
                    Err(e) => eprintln!("DRILL\t{slope}\t{t}\t{fix}\t{v}\t{a}\t{e}"),
                }
            }
        }
    }
}
