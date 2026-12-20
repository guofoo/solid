use solid_engine::*;
use solid_model::Document;
use std::f64::consts::{FRAC_PI_2, PI};
use std::fs;

const BASE: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co";

fn circle(r: f64) -> Outline { Outline::Circle { center: [0.; 2], radius: r } }
fn rect(s: f64) -> Outline { Outline::Rect { center: [0.; 2], size: [s, s] } }

fn run_case(mode: &str, name: &str, r: f64, deg: f64, pieces: usize, round: bool, size_frac: f64, save: bool) {
    let s = r * size_frac;
    let total_rad = deg.to_radians();
    let xy = |u: f64| [r * u.sin(), r * (1. - u.cos())];
    let mut segs = Vec::new();
    for i in 0..pieces {
        let a0 = (i as f64) * total_rad / (pieces as f64);
        let a1 = ((i + 1) as f64) * total_rad / (pieces as f64);
        let am = 0.5 * (a0 + a1);
        segs.push(Segment::Arc { through: xy(am), to: xy(a1) });
    }
    let mut d = Document::new();
    let sk_p = d.add_sketch(Plane::Yz);
    let out = if round { circle(s / 2.) } else { rect(s) };
    d.try_sketch_add(sk_p, out).unwrap();
    let sk_r = d.add_sketch(Plane::Xy);
    d.sketch_add_path(sk_r, [0.; 2], &segs, &[]).unwrap();
    let id = d.sweep(sk_p, sk_r).unwrap();
    if save && mode == "trial" {
        fs::create_dir_all(format!("{BASE}/finding_parts")).unwrap();
        fs::write(format!("{BASE}/finding_parts/{name}.solid.unchecked"), d.to_json()).unwrap();
    }
    let body = d.tagged_solid_of(id).unwrap();
    let (sec_a, perim, var) = if round {
        (PI * s * s / 4., PI * s, s * s / 16.)
    } else {
        (s * s, 4. * s, s * s / 12.)
    };
    let l = r * total_rad;
    let hv = sec_a * l;
    let ha = perim * l + 2. * sec_a;
    let rho = r + var / r;
    let hx = rho * (1. - total_rad.cos()) / total_rad;
    let hy = r - rho * total_rad.sin() / total_rad;
    for (route, mut eng) in [("new", MeshEngine::new()), ("command", MeshEngine::for_command()), ("mesh", MeshEngine::mesh_only())] {
        let m = eng.build(&body).unwrap();
        let v = m.shown_volume(0.);
        let vs = shown_step(v.error);
        let vw = rounded_within(v.value, v.error);
        let a = m.shown_area(0.);
        let as_ = shown_step(a.error);
        let aw = rounded_within(a.value, a.error);
        let (c, ce) = m.shown_centre(0.);
        let cs = shown_step(ce);
        let cxw = rounded_within(c[0], ce);
        let cyw = rounded_within(c[1], ce);
        if route == "new" {
            println!(
                "{mode:5} | {name:28} | tris={:5} | V: show={vw:<10} hand={hv:<12.6} val={:<12.6} err={:<9.6} step={:<6} ({:.2}s) | A: show={aw:<10} hand={ha:<11.6} step={:<5} ({:.2}s) | C: show=({cxw:.4},{cyw:.4}) hand=({hx:.6},{hy:.6}) val=({:.6},{:.6}) err={ce:.6} step={cs} ({:.2}s, {:.2}s)",
                m.indices.len() / 3,
                v.value, v.error, vs, (vw - hv).abs() / vs,
                as_, (aw - ha).abs() / as_,
                c[0], c[1], (cxw - hx).abs() / cs, (cyw - hy).abs() / cs,
            );
        } else {
            // Confirm command/mesh agree
            let m0 = MeshEngine::new().build(&body).unwrap();
            assert!((m.volume - m0.volume).abs() < 1e-9, "{name} {route} differed from new");
        }
    }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    run_case(&mode, "arc_5deg_R30_round_0.5", 30., 5., 1, true, 0.5, true);
    run_case(&mode, "arc_6deg_R5_round_0.5", 5., 6., 1, true, 0.5, true);
    run_case(&mode, "arc_3deg_R200_round_0.5", 200., 3., 1, true, 0.5, true);
    run_case(&mode, "arc_4deg_R100_round_0.3", 100., 4., 1, true, 0.3, false);
    run_case(&mode, "arc_5deg_R15_round_0.3", 15., 5., 1, true, 0.3, false);
    run_case(&mode, "arc_6deg_R100_round_0.1", 100., 6., 1, true, 0.1, true);
    run_case(&mode, "arc_2deg_R30_square_0.3", 30., 2., 1, false, 0.3, true);
    run_case(&mode, "arc_9deg_R15_square_0.5", 15., 9., 1, false, 0.5, true);
    // Chained short arcs making a full 90 deg bend!
    run_case(&mode, "chain_18x5deg_R30_round_0.5", 30., 90., 18, true, 0.5, true);
    run_case(&mode, "chain_9x10deg_R30_round_0.5", 30., 90., 9, true, 0.5, false);
    run_case(&mode, "chain_15x6deg_R5_round_0.5", 5., 90., 15, true, 0.5, true);
    run_case(&mode, "chain_18x5deg_R30_sq_0.33", 30., 90., 18, false, 10./30., false);
    // What about a Hole drilled into arc_5deg_R30_round_0.5 or chain_18x5deg_R30_round_0.5?
    let _ = FRAC_PI_2;
}
