use solid_engine::*;
use solid_model::Document;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fs;

const BASE: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co";

fn frame(plane: Plane) -> SketchFrame {
    SketchFrame { plane, position: [0.; 3], rotation: [0.; 3] }
}
fn circle(radius: f64) -> Outline {
    Outline::Circle { center: [0.; 2], radius }
}
fn rect(center: [f64; 2], size: [f64; 2]) -> Outline {
    Outline::Rect { center, size }
}

fn check_sweep(label: &str, prof: Vec<Outline>, start: P2, segs: Vec<Segment>, closed: bool, hv: f64, ha: f64, hc: Option<P3>) -> (bool, bool, bool) {
    let solid = Solid::Sweep {
        profile: Box::new(ProfileSection { frame: frame(Plane::Yz), profile: Profile { outlines: prof } }),
        path: Box::new(SweepPath { frame: frame(Plane::Xy), start, segments: segs, closed }),
    };
    let m = match MeshEngine::new().build(&solid) {
        Ok(m) => m,
        Err(e) => {
            println!("ERR | {label} | {}", e.message);
            return (false, false, false);
        }
    };
    let v = m.shown_volume(0.);
    let vs = shown_step(v.error);
    let vw = rounded_within(v.value, v.error);
    let v_off = (vw - hv).abs() > vs;
    let v_est = (v.value - hv).abs() > v.error;

    let a = m.shown_area(0.);
    let as_ = shown_step(a.error);
    let aw = rounded_within(a.value, a.error);
    let a_off = (aw - ha).abs() > as_;

    let (c, ce) = m.shown_centre(0.);
    let cs = shown_step(ce);
    let mut c_off = false;
    let mut c_ratio = 0.0_f64;
    if let Some(h) = hc {
        for j in 0..3 {
            let cw = rounded_within(c[j], ce);
            let r = (cw - h[j]).abs() / cs;
            if r > c_ratio { c_ratio = r; }
            if r > 1.0 { c_off = true; }
        }
    }
    if v_off || a_off || c_off || label.starts_with("EXPLICIT_") {
        println!(
            "OUT | {label} | tris={} | V: show={vw} hand={hv:.6} step={vs} val={:.6} err={:.6} ({:.2}s, est_miss={v_est}) | A: show={aw} hand={ha:.6} step={as_} ({:.2}s) | C_max={:.2}s(step={cs}) showC=({:.4},{:.4},{:.4})",
            m.indices.len() / 3,
            v.value, v.error, (vw - hv).abs() / vs,
            (aw - ha).abs() / as_,
            c_ratio,
            rounded_within(c[0], ce), rounded_within(c[1], ce), rounded_within(c[2], ce),
        );
    }
    (v_off, a_off, c_off)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    println!("=== PROBE2 MODE: {mode} ===");

    // 1. Short & intermediate arc angle sweep: 1..=45 deg, plus 60, 120, 150
    println!("\n[1. ARC ANGLE SWEEP (1..45, 60, 120, 150 deg)]");
    let mut total = 0usize;
    let mut v_bad = 0usize;
    let mut a_bad = 0usize;
    let mut c_bad = 0usize;
    let mut angles: Vec<f64> = (1..=45).map(|d| d as f64).collect();
    angles.extend([60., 120., 150.]);
    for &deg in &angles {
        for r in [5., 15., 30., 100., 200.] {
            for size in [0.1, 0.3, 0.5] {
                for shape in ["square", "round", "in", "out", "tube"] {
                    total += 1;
                    let t = deg.to_radians();
                    let xy = |u: f64| [r * u.sin(), r * (1. - u.cos())];
                    let segs = vec![Segment::Arc { through: xy(t / 2.), to: xy(t) }];
                    let s = r * size;
                    let d = match shape { "in" => s / 4., "out" => -s / 4., _ => 0. };
                    let h = if d == 0. { s } else { 0.75 * s };
                    let (out, sec_a, perim, var) = match shape {
                        "round" => (vec![circle(s / 2.)], PI * s * s / 4., PI * s, s * s / 16.),
                        "tube" => (vec![circle(s / 2.), circle(s / 4.)], 3. * PI * s * s / 16., 1.5 * PI * s, 5. * s * s / 64.),
                        _ => (vec![rect([0., d], [s, h])], s * h, 2. * (s + h), h * h / 12.),
                    };
                    let length = t * r - d * t;
                    let hv = sec_a * length;
                    let ha = perim * length + 2. * sec_a;
                    let a_r = r - d;
                    let rho = a_r + var / a_r;
                    let hc = [rho * (1. - t.cos()) / t, r - rho * t.sin() / t, 0.];
                    let label = format!("arc_{deg}deg_R{r}_{shape}_{size}");
                    let (vo, ao, co) = check_sweep(&label, out, [0., 0.], segs, false, hv, ha, Some(hc));
                    if vo { v_bad += 1; }
                    if ao { a_bad += 1; }
                    if co { c_bad += 1; }
                }
            }
        }
    }
    println!("ANGLE_SWEEP_SUMMARY | total={total} v_bad={v_bad} a_bad={a_bad} c_bad={c_bad}");

    // 2. Fixed closed full circles (2x180 and 3x120) + chained short arcs (9x10 deg = 90 deg, 18x5 deg = 90 deg)
    println!("\n[2. CLOSED CIRCLES & CHAINED ARCS]");
    {
        let r = 30.0;
        let s = 10.0;
        let hv = s * s * TAU * r;
        let ha = 4. * s * TAU * r;
        let hc = Some([0., r, 0.]);
        // 2 x 180 deg, exact return to [0., 0.]
        let segs2 = vec![
            Segment::Arc { through: [r, r], to: [0., 2. * r] },
            Segment::Arc { through: [-r, r], to: [0., 0.] },
        ];
        check_sweep("EXPLICIT_circle_2arcs_R30_sq10", vec![rect([0., 0.], [s, s])], [0., 0.], segs2.clone(), true, hv, ha, hc);
        let hv_r = PI * 16. * TAU * r;
        let ha_r = 8. * PI * TAU * r;
        check_sweep("EXPLICIT_circle_2arcs_R30_r4", vec![circle(4.)], [0., 0.], segs2, true, hv_r, ha_r, hc);

        // 3 x 120 deg, exact return to [0., 0.]
        let pt = |deg: f64| {
            let rad = (-90. + deg).to_radians();
            [r * rad.cos(), r + r * rad.sin()]
        };
        let segs3 = vec![
            Segment::Arc { through: pt(60.), to: pt(120.) },
            Segment::Arc { through: pt(180.), to: pt(240.) },
            Segment::Arc { through: pt(300.), to: [0., 0.] },
        ];
        check_sweep("EXPLICIT_circle_3arcs_R30_sq10", vec![rect([0., 0.], [s, s])], [0., 0.], segs3, true, hv, ha, hc);

        // Chained 90 deg bend made of N equal sub-arcs (R=30, 20mm square!)
        for n in [2usize, 3, 6, 9, 18] {
            let mut segs = Vec::new();
            for i in 0..n {
                let a0 = (i as f64) * FRAC_PI_2 / (n as f64);
                let a1 = ((i + 1) as f64) * FRAC_PI_2 / (n as f64);
                let am = 0.5 * (a0 + a1);
                let xy = |u: f64| [r * u.sin(), r * (1. - u.cos())];
                segs.push(Segment::Arc { through: xy(am), to: xy(a1) });
            }
            let l = FRAC_PI_2 * r;
            let rho = r + 400. / (12. * r);
            check_sweep(
                &format!("EXPLICIT_chain_{n}x_90deg_R30_sq20"),
                vec![rect([0., 0.], [20., 20.])],
                [0., 0.], segs, false,
                400. * l, 80. * l + 800., Some([rho * 2. / PI, r - rho * 2. / PI, 0.]),
            );
        }
    }

    // 3. Gentle non-tangent kinks (line+arc and opposite arcs with 2x2 square so setback < first leg)
    println!("\n[3. GENTLE NON-TANGENT KINKS]");
    {
        // Line (0,0)->(30,0), then R=30 90-deg arc whose start tangent is at +10 deg (kink of 10 deg)
        let r = 30.0;
        let kink = 10f64.to_radians();
        // Arc starts at (30,0) with tangent (cos kink, sin kink), center is at (30 - r*sin kink, r*cos kink)
        let cx = 30. - r * kink.sin();
        let cy = r * kink.cos();
        let a0 = -FRAC_PI_2 + kink;
        let a1 = a0 + FRAC_PI_2;
        let am = 0.5 * (a0 + a1);
        let seg = Segment::Arc {
            through: [cx + r * am.cos(), cy + r * am.sin()],
            to: [cx + r * a1.cos(), cy + r * a1.sin()],
        };
        let s = 2.0;
        let l = 30. + r * FRAC_PI_2;
        // Exact volume of mitered 10-deg corner + arc: symmetric 2x2 square centered on path -> Pappus exact = 4 * L!
        check_sweep("EXPLICIT_kink10_line_arc_R30_sq2", vec![rect([0., 0.], [s, s])], [0., 0.],
            vec![Segment::Line { to: [30., 0.] }, seg], false, s * s * l, 4. * s * l + 2. * s * s, None);

        // Two opposite arcs meeting at a 10 deg kink (2x2 square, R=30)
        // Arc 1: CCW 60 deg from (0,0) around (0,30) -> ends at (30*sin60, 30*(1-cos60)) with tangent at +60 deg.
        // Arc 2: CW 60 deg starting there with tangent at +50 deg (10 deg kink CW): center at p + 30*(sin50, -cos50)
        let a1_end = 60f64.to_radians();
        let p_mid = [r * a1_end.sin(), r * (1. - a1_end.cos())];
        let seg1 = Segment::Arc { through: [r * (a1_end/2.).sin(), r * (1. - (a1_end/2.).cos())], to: p_mid };
        let t2 = 50f64.to_radians();
        let c2x = p_mid[0] + r * t2.sin();
        let c2y = p_mid[1] - r * t2.cos();
        // Starting angle around c2 is (p_mid - c2) = (-sin50, cos50) -> angle = pi/2 + 50 deg = 140 deg, going CW 60 deg to 80 deg
        let b0 = (90. + 50f64).to_radians();
        let b1 = (90. - 10f64).to_radians();
        let bm = 0.5 * (b0 + b1);
        let seg2 = Segment::Arc {
            through: [c2x + r * bm.cos(), c2y + r * bm.sin()],
            to: [c2x + r * b1.cos(), c2y + r * b1.sin()],
        };
        let l2 = 2. * r * a1_end;
        check_sweep("EXPLICIT_kink10_opp_arcs_R30_sq2", vec![rect([0., 0.], [s, s])], [0., 0.],
            vec![seg1, seg2], false, s * s * l2, 4. * s * l2 + 2. * s * s, None);
    }

    // 4. Changelog 90_R5_round shell using counts.rs exact formula
    println!("\n[4. CHANGELOG 90_R5_round SHELL EXACT REPRO]");
    {
        let r = 5.0;
        let a = 90f64.to_radians();
        let xy = |t: f64| [r * t.sin(), r * (1. - t.cos())];
        let segs = vec![Segment::Arc { through: xy(a / 2.), to: xy(a) }];
        let s = r / 2.;
        let mut d = Document::new();
        let sk_p = d.add_sketch(Plane::Yz);
        d.try_sketch_add(sk_p, circle(s / 2.)).unwrap();
        let sk_r = d.add_sketch(Plane::Xy);
        d.sketch_add_path(sk_r, [0.; 2], &segs, &[]).unwrap();
        let b = d.sweep(sk_p, sk_r).unwrap();
        let end = FacePick { point: [0., 0., 0.], normal: [-1., 0., 0.] };
        let id = d.shell(b, s * 0.045, Some(end)).unwrap();
        let d = Document::from_json(&d.to_json()).unwrap();
        let m = MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        println!("CHANGELOG_SHELL_COUNTSRS | faces={} edges={} tris={} rawV={:.9}", m.face_info.len(), m.edge_info.len(), m.indices.len() / 3, m.volume);
    }

    // 5. Check resolved face/edge targets of all 48 main-saved docs
    println!("\n[5. MAIN-SAVED DOCS RESOLVED PICK TARGETS]");
    let saved_dir = format!("{BASE}/main_saved_docs");
    let mut files: Vec<_> = fs::read_dir(&saved_dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).collect();
    files.sort();
    for p in files {
        let key = p.file_name().unwrap().to_string_lossy().replace(".solid.unchecked", "");
        let json = fs::read_to_string(&p).unwrap();
        let d = Document::from_json(&json).unwrap();
        let items = d.items();
        let last = items.last().unwrap();
        // Find the Sweep item (id 3) and inspect how last's pick resolves on Sweep's mesh
        let sw_id = 3;
        let m_sw = MeshEngine::new().build(&d.tagged_solid_of(sw_id).unwrap()).unwrap();
        let info = match &last.kind {
            solid_model::Kind::Shell { open, .. } => {
                let fdesc: Vec<String> = open.iter().map(|fp| {
                    m_sw.face_at(fp.point, fp.normal).map(|i| {
                        let f = &m_sw.face_info[i as usize];
                        format!("face={} n={:?} mid=({:.3},{:.3},{:.3})", i, f.normal, f.middle[0], f.middle[1], f.middle[2])
                    }).unwrap_or_else(|| "NONE".into())
                }).collect();
                format!("shell_open -> {}", fdesc.join(", "))
            }
            solid_model::Kind::Hole { at, .. } => {
                let fi = m_sw.face_at(at.point, at.normal);
                let fdesc = fi.map(|i| {
                    let f = &m_sw.face_info[i as usize];
                    format!("face={} n={:?} mid=({:.3},{:.3},{:.3})", i, f.normal, f.middle[0], f.middle[1], f.middle[2])
                }).unwrap_or_else(|| "NONE".into());
                format!("hole_at -> {fdesc}")
            }
            solid_model::Kind::Fillet { edges, .. } | solid_model::Kind::Chamfer { edges, .. } => {
                let edesc: Vec<String> = edges.iter().map(|&pt| {
                    m_sw.edge_at(pt).map(|i| {
                        let e = &m_sw.edge_info[i as usize];
                        format!("edge={} len={:.3}", i, e.length)
                    }).unwrap_or_else(|| "NONE".into())
                }).collect();
                format!("edge_pick -> {}", edesc.join(", "))
            }
            _ => "no_face_edge_pick".into(),
        };
        println!("PICK | {key} | {info}");
    }
}
