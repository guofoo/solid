//! Review DW Item 4 Place-with-scale-2 probe (run inside crates/engine/tests/).
use makepad_csg_brep_model::engine::Engine;
use makepad_csg_cad::{Shape, Sketch};
use makepad_csg_graph::edges::{EdgeFilter, EdgeSel};
use makepad_csg_graph::{BrepOp, BrepStep, Plane as GPlane};
use std::f64::consts::SQRT_2;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

const OUT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferfit1/r4";

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "trial".to_string())
}

fn key(n: u64) -> [u8; 32] {
    let mut k = [0u8; 32];
    k[..8].copy_from_slice(&n.to_le_bytes());
    k
}

fn hand_prism_bottom_chamfer(pts: &[[f64; 2]], h: f64, s: f64) -> (f64, f64, [f64; 3]) {
    let n = pts.len();
    let mut sa = 0.0;
    let mut mx = 0.0;
    let mut my = 0.0;
    let mut sp = 0.0;
    for i in 0..n {
        let [x0, y0] = pts[i];
        let [x1, y1] = pts[(i + 1) % n];
        let a = 0.5 * (x0 * y1 - x1 * y0);
        sa += a;
        mx += a * (x0 + x1) / 3.0;
        my += a * (y0 + y1) / 3.0;
        sp += (x1 - x0).hypot(y1 - y0);
    }
    let sv = sa * h;
    let st_a = 2.0 * sa + sp * h;
    let st_c = [mx / sa, my / sa, 0.5 * h];
    let mut v_cut = 0.0;
    let mut m_cut = [0.0; 3];
    let mut a_bot = 0.0;
    let mut a_side = 0.0;
    for i in 0..n {
        let mut a = pts[i];
        let mut b = pts[(i + 1) % n];
        if a[1] >= s && b[1] >= s {
            continue;
        }
        if a[1] > s || b[1] > s {
            let t = (s - a[1]) / (b[1] - a[1]);
            let hit = [a[0] + t * (b[0] - a[0]), s];
            if a[1] > s { a = hit; } else { b = hit; }
        }
        a_side += (b[0] - a[0]).hypot(b[1] - a[1]) * (s - 0.5 * (a[1] + b[1]));
        let tri = 0.5 * (a[0] * (b[1] - s) - b[0] * (a[1] - s));
        a_bot += tri;
        let p0 = [0.0, s];
        for (u, w) in [(a, b), (a, p0), (b, p0)] {
            let xm = 0.5 * (u[0] + w[0]);
            let ym = 0.5 * (u[1] + w[1]);
            let zm = s - ym;
            let dv = (tri / 3.0) * zm;
            v_cut += dv;
            m_cut[0] += dv * xm;
            m_cut[1] += dv * ym;
            m_cut[2] += dv * 0.5 * zm;
        }
    }
    let v = sv - v_cut;
    let a = st_a - a_bot - a_side + SQRT_2 * a_bot;
    let c = std::array::from_fn(|i| (sv * st_c[i] - m_cut[i]) / v);
    (v, a, c)
}

#[test]
fn item4_place_scale2() {
    fs::create_dir_all(OUT_DIR).unwrap();
    let mut f = File::create(PathBuf::from(OUT_DIR).join(format!("{}-item4-scale2.tsv", tag()))).unwrap();
    writeln!(f, "stock\tscale\tlocal_before\tlocal_after\tv_raw\tv_hand\tv_err\tv_ok\ta_raw\ta_hand\ta_err\ta_ok\tc_ok").unwrap();

    let trap = vec![[0., 0.], [30., 0.], [30., 6.], [20., 6.], [17., 2.], [13., 2.], [10., 6.], [0., 6.]];
    let two_n = vec![[0., 0.], [30., 0.], [30., 6.], [24., 6.], [24., 2.], [20., 2.], [20., 6.], [12., 6.], [9., 2.], [6., 6.], [0., 6.]];
    let step = vec![[0., 0.], [30., 0.], [30., 2.], [15., 2.], [15., 6.], [0., 6.]];

    let engine = Engine::default();
    let stop = || false;
    let mut nk = 1u64;
    let s = 1.99997;

    for (name, pts) in [("trap_notch", &trap), ("two_notches", &two_n), ("step_in_side", &step)] {
        for skin in [false,true]{
        let mut shapes=vec![Shape::Polygon {points:pts.clone(),fillet:0.}];
        if skin {shapes.push(Shape::Circle{center:[3.,3.5],r:0.5});}
        let sk=Sketch::new(shapes);
        let k_ex = key(nk); nk += 1;
        let k_ch = key(nk); nk += 1;
        let k_pl = key(nk); nk += 1;
        let ex_step = BrepStep { key: k_ex, op: BrepOp::Extrude { sketch: sk, plane: GPlane::Xy, height: 20., both: false }, inputs: vec![] };
        let ch_step = BrepStep {
            key: k_ch,
            op: BrepOp::Chamfer {
                size: s,
                edges: EdgeSel { any: vec![EdgeFilter { near: Some([15., 0., 0.]), ..Default::default() }], named: vec![] },
            },
            inputs: vec![k_ex],
        };
        let base_props = engine.display_properties(vec![ex_step.clone(), ch_step.clone()], &stop).unwrap();
        let sc = 2.0_f64;
        let pl_step = BrepStep { key: k_pl, op: BrepOp::Place { at: [0.; 3], rotate: [0.; 3], scale: [sc; 3] }, inputs: vec![k_ch] };
        let props = engine.display_properties(vec![ex_step.clone(), ch_step.clone(), pl_step], &stop).unwrap();
        let area: f64 = props.faces.iter().map(|fa| fa.size).sum();
        let (mut hv0, mut ha0, mut hc0) = hand_prism_bottom_chamfer(pts, 20.0, s);
        let name=format!("{name}-skin{skin}");
        if skin{
        let dv=5.*std::f64::consts::PI;
        hc0=std::array::from_fn(|i|(hc0[i]*hv0-[3.,3.5,10.][i]*dv)/(hv0-dv));
        hv0-=dv;ha0+=19.5*std::f64::consts::PI;
        }
        let (hv, ha, hc) = (hv0 * sc.powi(3), ha0 * sc.powi(2), hc0.map(|x| x * sc));
        let pw = props.chamfer_weld;
        let p=pw.local.unwrap();let v_err=(props.volume-p.volume).abs()+p.volume_rounding+if p.needs_skin{pw.volume.max(area*pw.distance)}else{0.};
        let a_err=(area-p.area).abs().max(p.face_bound)+p.area_rounding+area*1e-9+if p.needs_skin{pw.area}else{0.};
        let [lo, hi] = [props.bounds.0, props.bounds.1];
        let diag = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt();
        let c_err=(0..3).map(|i|props.centre[i]-p.moment[i]/p.volume).fold(0.,f64::hypot)+2.*diag*(p.volume_rounding+if p.needs_skin{pw.volume}else{0.})/p.volume;
        let v_ok = (hv - props.volume).abs() <= v_err;
        let a_ok = (ha - area).abs() <= a_err;
        let c_ok = (0..3).all(|i| (hc[i] - props.centre[i]).abs() <= c_err);
        let local_before = format!("{:?}", base_props.chamfer_weld.local.is_some());
        let local_after = format!("{:?}", pw.local.is_some());
        writeln!(
            f,
            "{name}\t{sc}\t{local_before}\t{local_after}\t{:.9}\t{:.9}\t{:.6e}\t{v_ok}\t{:.9}\t{:.9}\t{:.6e}\t{a_ok}\t{c_ok}",
            props.volume, hv, v_err, area, ha, a_err
        )
        .unwrap();
        assert!(v_ok && a_ok && c_ok, "{name} scale={sc} failed");
        assert_eq!(p.needs_skin,skin);
        let bad=BrepStep{key:key(nk),op:BrepOp::Place{at:[0.;3],rotate:[0.;3],scale:[2.,1.,1.]},inputs:vec![k_ch]};nk+=1;
        let answer=engine.display_properties(vec![ex_step,ch_step,bad],&stop);
        assert!(answer.is_err());
        writeln!(f,"{name}\t2x1x1\t{local_before}\trefused").unwrap();
    }}
}
