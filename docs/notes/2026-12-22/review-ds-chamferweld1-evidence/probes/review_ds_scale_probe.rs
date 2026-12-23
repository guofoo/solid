//! Review DS Item 3 probe: BrepOp::Place with scale 2 and 0.5 on welded stocks.
use makepad_csg_brep_model::engine::Engine;
use makepad_csg_cad::{Shape, Sketch};
use makepad_csg_graph::edges::{EdgeFilter, EdgeSel};
use makepad_csg_graph::{BrepOp, BrepStep, Plane as GPlane};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn key(n: u64) -> [u8; 32] {
    let mut k = [0u8; 32];
    k[..8].copy_from_slice(&n.to_le_bytes());
    k
}

fn poly_area_perim_centroid(pts: &[[f64; 2]]) -> (f64, f64, [f64; 2]) {
    let mut area = 0.;
    let mut mx = 0.;
    let mut my = 0.;
    let mut perim = 0.;
    let n = pts.len();
    for i in 0..n {
        let [x, y] = pts[i];
        let [u, v] = pts[(i + 1) % n];
        let a = (x * v - y * u) / 2.;
        area += a;
        mx += a * (x + u) / 3.;
        my += a * (y + v) / 3.;
        perim += (x - u).hypot(y - v);
    }
    (area, perim, [mx / area, my / area])
}

#[test]
fn item3_place_scale() {
    let dir = PathBuf::from("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-ds/tables");
    let _ = fs::create_dir_all(&dir);
    let mut f = File::create(dir.join("trial-item3-scale.tsv")).unwrap();
    writeln!(f, "stock\tscale\tv_raw\tv_hand\tv_err_weld\tv_ok\ta_raw\ta_hand\ta_err_weld\ta_ok\tc_ok\tweld_v\tweld_a\tweld_d\tratio_v\tratio_a\tratio_d").unwrap();

    let stocks: &[(&str, f64, f64, f64, f64, f64, f64)] = &[
        ("ang60", 60., 45., 28., 2.0, 10., 14.),
        ("ang90", 90., 45., 28., 2.0, 20., 14.),
        ("ang120", 120., 45., 28., 2.0, 22., 14.),
        ("ang150", 150., 45., 28., 2.0, 22., 14.),
        ("size_2mm", 90., 2.0, 2.0, 0.25, 1.4, 1.0),
        ("size_2000mm", 90., 2000., 2000., 15.0, 1600., 1000.),
    ];

    let engine = Engine::default();
    let stop = || false;
    let mut next_k = 1u64;

    for &(name, angle, h, l, w, top_x, top_y) in stocks {
        let b = (180. - angle).to_radians();
        let p1 = [l + w * b.cos(), w * b.sin()];
        let sk = Sketch::new(vec![Shape::Polygon {
            points: vec![[0., 0.], [l, 0.], p1, [top_x, top_y], [0., top_y]],
            fillet: 0.0,
        }]);
        let s = w - 1e-5;
        let k_ex = key(next_k); next_k += 1;
        let k_ch = key(next_k); next_k += 1;
        let ex_step = BrepStep { key: k_ex, op: BrepOp::Extrude { sketch: sk, plane: GPlane::Xy, height: h, both: false }, inputs: vec![] };
        let ch_step = BrepStep {
            key: k_ch,
            op: BrepOp::Chamfer {
                size: s,
                edges: EdgeSel { any: vec![EdgeFilter { near: Some([l, 0., h / 2.]), ..Default::default() }], named: vec![] },
            },
            inputs: vec![k_ex],
        };
        let base_steps = vec![ex_step.clone(), ch_step.clone()];
        let base_props = engine.display_properties(base_steps.clone(), &stop).unwrap();
        let bw = base_props.chamfer_weld;
        assert!(bw.distance > 0., "{name} should have weld");

        // Hand figures for unscaled chamfered stock
        let ps = [l + s * b.cos(), s * b.sin()];
        let (sec_a, sec_p, sec_c) = poly_area_perim_centroid(&[[0., 0.], [l - s, 0.], ps, p1, [top_x, top_y], [0., top_y]]);
        let h_v0 = sec_a * h;
        let h_a0 = 2. * sec_a + sec_p * h;
        let h_c0 = [sec_c[0], sec_c[1], h / 2.];

        for &sc in &[2.0f64, 0.5f64] {
            let k_pl = key(next_k); next_k += 1;
            let pl_step = BrepStep {
                key: k_pl,
                op: BrepOp::Place { at: [0.; 3], rotate: [0.; 3], scale: [sc; 3] },
                inputs: vec![k_ch],
            };
            let steps = vec![ex_step.clone(), ch_step.clone(), pl_step];
            let props = engine.display_properties(steps.clone(), &stop).unwrap();
            let area: f64 = props.faces.iter().map(|face| face.size).sum();
            let pw = props.chamfer_weld;
            let hv = h_v0 * sc.powi(3);
            let ha = h_a0 * sc.powi(2);
            let hc = h_c0.map(|c| c * sc);

            let v_err = pw.volume.max(area * pw.distance);
            let a_err = pw.area; // lower bound of exact.rs's area error (exact.rs adds final triangles too)
            let [lo, hi] = [props.bounds.0, props.bounds.1];
            let diag = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt();
            let c_err = 2. * v_err * diag / props.volume.abs();

            let v_ok = (hv - props.volume).abs() <= v_err;
            let a_ok = (ha - area).abs() <= a_err;
            let c_ok = (0..3).all(|i| (hc[i] - props.centre[i]).abs() <= c_err);

            writeln!(
                f,
                "{name}\t{sc}\t{:.12}\t{:.12}\t{:.12}\t{}\t{:.12}\t{:.12}\t{:.12}\t{}\t{}\t{:.12}\t{:.12}\t{:.12}\t{:.9}\t{:.9}\t{:.9}",
                props.volume, hv, v_err, v_ok,
                area, ha, a_err, a_ok, c_ok,
                pw.volume, pw.area, pw.distance,
                pw.volume / bw.volume, pw.area / bw.area, pw.distance / bw.distance,
            ).unwrap();
            assert!(v_ok && a_ok && c_ok, "{name} scale={sc} failed hand check");
            assert!((pw.volume / bw.volume - sc.powi(3)).abs() < 1e-12);
            assert!((pw.area / bw.area - sc.powi(2)).abs() < 1e-12);
            assert!((pw.distance / bw.distance - sc).abs() < 1e-12);
        }
    }
}
