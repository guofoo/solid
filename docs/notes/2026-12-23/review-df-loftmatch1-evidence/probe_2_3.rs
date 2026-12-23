// Review DF probe for Items 2 (30 Lofts joined anew) and 3 (22 Lofts built as before / edge).
// Reads no file of the branch's tests. Uses only solid_engine.
use solid_engine::{
    rounded_within, shown_step, FacePick, HoleShape, Mesh, MeshEngine, Outline, Plane, Profile,
    ProfileSection, Segment, SketchFrame, Solid, P2, P3,
};
use std::io::Write;
use std::time::Duration;

fn rot(p: P2, deg: f64) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

fn shift_pts(pts: &[P2], dx: f64, dy: f64) -> Vec<P2> {
    pts.iter().map(|p| [p[0] + dx, p[1] + dy]).collect()
}

fn rect(w: f64, h: f64, turn: f64, off: P2) -> Vec<P2> {
    [
        [-w / 2., -h / 2.],
        [w / 2., -h / 2.],
        [w / 2., h / 2.],
        [-w / 2., h / 2.],
    ]
    .iter()
    .map(|&p| {
        let q = rot(p, turn);
        [q[0] + off[0], q[1] + off[1]]
    })
    .collect()
}

fn reg_poly(n: usize, r: f64, turn_deg: f64, off: P2) -> Vec<P2> {
    (0..n)
        .map(|k| {
            let a = (k as f64) * std::f64::consts::TAU / (n as f64) + turn_deg.to_radians();
            [r * a.cos() + off[0], r * a.sin() + off[1]]
        })
        .collect()
}

fn l_shape(w: f64, h: f64, nw: f64, nh: f64, turn: f64, off: P2) -> Vec<P2> {
    let raw = [
        [-w / 2., -h / 2.],
        [w / 2., -h / 2.],
        [w / 2., h / 2. - nh],
        [w / 2. - nw, h / 2. - nh],
        [w / 2. - nw, h / 2.],
        [-w / 2., h / 2.],
    ];
    raw.iter()
        .map(|&p| {
            let q = rot(p, turn);
            [q[0] + off[0], q[1] + off[1]]
        })
        .collect()
}

fn t_shape(w: f64, h: f64, stem_w: f64, bar_h: f64, turn: f64, off: P2) -> Vec<P2> {
    let raw = [
        [-stem_w / 2., -h / 2.],
        [stem_w / 2., -h / 2.],
        [stem_w / 2., h / 2. - bar_h],
        [w / 2., h / 2. - bar_h],
        [w / 2., h / 2.],
        [-w / 2., h / 2.],
        [-w / 2., h / 2. - bar_h],
        [-stem_w / 2., h / 2. - bar_h],
    ];
    raw.iter()
        .map(|&p| {
            let q = rot(p, turn);
            [q[0] + off[0], q[1] + off[1]]
        })
        .collect()
}

fn sec(z: f64, pts: &[P2]) -> ProfileSection {
    let outline = Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    };
    ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [0., 0., z],
            rotation: [0.; 3],
        },
        profile: Profile {
            outlines: vec![outline],
        },
    }
}

fn sec_rect(z: f64, w: f64, h: f64, off: P2) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [off[0], off[1], z],
            rotation: [0.; 3],
        },
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [0., 0.],
                size: [w, h],
            }],
        },
    }
}

// Independent area & centroid for hand-volume calculation.
fn poly_area_centroid(pts: &[P2]) -> (f64, P2) {
    let n = pts.len();
    let (mut a2, mut cx, mut cy) = (0., 0., 0.);
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        let w = p[0] * q[1] - q[0] * p[1];
        a2 += w;
        cx += (p[0] + q[0]) * w;
        cy += (p[1] + q[1]) * w;
    }
    (0.5 * a2, [cx / (3. * a2), cy / (3. * a2)])
}

// Independent least-turn corner shift matching N-467.
fn hand_match_shift(a: &[P2], b: &[P2]) -> usize {
    let n = a.len();
    assert_eq!(n, b.len());
    let (_, ca) = poly_area_centroid(a);
    let (_, cb) = poly_area_centroid(b);
    let ac: Vec<P2> = a.iter().map(|p| [p[0] - ca[0], p[1] - ca[1]]).collect();
    let bc: Vec<P2> = b.iter().map(|p| [p[0] - cb[0], p[1] - cb[1]]).collect();
    let size: f64 = ac
        .iter()
        .chain(&bc)
        .map(|p| p[0] * p[0] + p[1] * p[1])
        .sum();
    let sum_sq = |k: usize| -> f64 {
        (0..n)
            .map(|i| {
                let (p, q) = (ac[i], bc[(i + k) % n]);
                (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)
            })
            .sum()
    };
    let ccw_turn = |k: usize| -> f64 {
        (0..n)
            .map(|i| {
                let (p, q) = (ac[i], bc[(i + k) % n]);
                p[0] * q[1] - p[1] * q[0]
            })
            .sum()
    };
    let mut best = 0;
    for k in 1..n {
        let (sk, sb) = (sum_sq(k), sum_sq(best));
        if sk < sb - 1e-9 * size || (sk <= sb + 1e-9 * size && ccw_turn(k) > ccw_turn(best)) {
            best = k;
        }
    }
    best
}

// Independent analytical volume of straight-line ruled solid between parallel polygon sections:
// V = sum_pair dz * 0.5 * sum_i ( (1/3)(a_i x a_{i+1}) + (1/6)(a_i x b_{i+1} + b_i x a_{i+1}) + (1/3)(b_i x b_{i+1}) )
fn hand_ruled_volume(rings: &[(f64, Vec<P2>)]) -> f64 {
    let mut total = 0.;
    let mut cur = rings[0].1.clone();
    for w in 0..rings.len() - 1 {
        let z0 = rings[w].0;
        let z1 = rings[w + 1].0;
        let next_raw = &rings[w + 1].1;
        let shift = hand_match_shift(&cur, next_raw);
        let n = cur.len();
        let next: Vec<P2> = (0..n).map(|i| next_raw[(i + shift) % n]).collect();
        let mut s = 0.;
        for i in 0..n {
            let j = (i + 1) % n;
            let (a0, a1) = (cur[i], cur[j]);
            let (b0, b1) = (next[i], next[j]);
            let c_aa = a0[0] * a1[1] - a0[1] * a1[0];
            let c_ab = a0[0] * b1[1] - a0[1] * b1[0];
            let c_ba = b0[0] * a1[1] - b0[1] * a1[0];
            let c_bb = b0[0] * b1[1] - b0[1] * b1[0];
            s += (c_aa + c_bb) / 3. + (c_ab + c_ba) / 6.;
        }
        total += (z1 - z0) * 0.5 * s;
        cur = next;
    }
    total
}

fn describe_mesh(res: &Result<std::sync::Arc<Mesh>, solid_engine::BuildError>) -> String {
    match res {
        Err(e) => format!("ERR\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t{}", e.message.replace('\t', " ").replace('\n', " ")),
        Ok(m) => {
            let sv = m.shown_volume(0.);
            let sa = m.shown_area(0.);
            let (sc, sc_err) = m.shown_centre(0.);
            let vw = rounded_within(sv.value, sv.error);
            let vs = shown_step(sv.error);
            let aw = rounded_within(sa.value, sa.error);
            let as_ = shown_step(sa.error);
            let cs = shown_step(sc_err);
            let route = if m.exact { "exact" } else { "about" };
            let reason = m
                .approximation_reason()
                .map(|r| r.replace('\t', " ").replace('\n', " "))
                .unwrap_or_default();
            format!(
                "{route}\t{:.12}\t{:016x}\t{:.12}\t{:016x}\t{:016x},{:016x},{:016x}\t{:.12}\t{:.12}\t{:.12}\t{:.12}\t{:.12}\t{:.12}\t{:.12}\t{:.12}\t{:.12}\t{reason}",
                m.volume,
                m.volume.to_bits(),
                m.area,
                m.area.to_bits(),
                m.centre[0].to_bits(),
                m.centre[1].to_bits(),
                m.centre[2].to_bits(),
                sv.value,
                sv.error,
                vw,
                vs,
                aw,
                as_,
                sc[0],
                sc_err,
                cs,
            )
        }
    }
}

#[test]
fn df_item2_thirty_lofts() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "name\thand_vol\troute\tvol\tvol_bits\tarea\tarea_bits\tcentre_bits\tsv_val\tsv_err\tvw\tvs\taw\tas\tsc0\tsc_err\tcs\treason").unwrap();

    let mut cases: Vec<(&str, Vec<(f64, Vec<P2>)>)> = Vec::new();
    // 1-6: Squares (turned, leaning, 3 and 4 sections)
    cases.push(("sq_turn20", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 20., [0., 0.]))]));
    cases.push(("sq_turn45", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 45., [0., 0.]))]));
    cases.push(("sq_turn46_lean", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 46., [12., -7.]))]));
    cases.push(("sq_turn_small_1e-4", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 1e-4, [0., 0.]))]));
    cases.push(("sq_3sec_turn", vec![(0., rect(30., 30., 0., [0., 0.])), (12., rect(24., 24., 18., [5., 2.])), (28., rect(18., 18., 35., [9., -3.]))]));
    cases.push(("sq_4sec_osc", vec![(0., rect(30., 30., 0., [0., 0.])), (10., rect(26., 26., 15., [3., 0.])), (20., rect(22., 22., -10., [6., 4.])), (32., rect(28., 28., 25., [2., 6.]))]));

    // 7-14: Rectangles (different proportions, turned, leaning, one corner moved, 3 and 4 sections)
    cases.push(("rect_40x20_20x20", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 20., 0., [0., 0.]))]));
    cases.push(("rect_40x20_20x40", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 40., 0., [0., 0.]))]));
    cases.push(("rect_40x20_30x20_lean", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(30., 20., 0., [10., 4.]))]));
    cases.push(("rect_100x4_2x2", vec![(0., rect(100., 4., 0., [0., 0.])), (20., rect(2., 2., 0., [0., 0.]))]));
    cases.push(("rect_40x20_25x15_turn25", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(25., 15., 25., [6., -5.]))]));
    {
        let mut top = rect(30., 20., 0., [0., 0.]);
        top[2][0] += 5.;
        top[2][1] += 3.;
        cases.push(("rect_one_corner_moved", vec![(0., rect(30., 20., 0., [0., 0.])), (25., top)]));
    }
    cases.push(("rect_3sec_diffprop_lean", vec![(0., rect(40., 20., 0., [0., 0.])), (12.5, rect(30., 20., 0., [5., 0.])), (25., rect(20., 30., 0., [10., 0.]))]));
    cases.push(("rect_4sec_inout_turn", vec![(0., rect(24., 12., 0., [0., 0.])), (8., rect(30., 16., 10., [2., 1.])), (17., rect(18., 20., 20., [4., -2.])), (25., rect(26., 14., 5., [7., 3.]))]));

    // 15-20: Hexagons (turned, leaning, scaled, one corner moved, 3 and 4 sections)
    cases.push(("hex_turn15", vec![(0., reg_poly(6, 20., 0., [0., 0.])), (25., reg_poly(6, 20., 15., [0., 0.]))]));
    cases.push(("hex_turn28_scaled_lean", vec![(0., reg_poly(6, 22., 0., [0., 0.])), (30., reg_poly(6, 14., 28., [8., -6.]))]));
    cases.push(("hex_turn30_tie", vec![(0., reg_poly(6, 18., 0., [0., 0.])), (20., reg_poly(6, 18., 30., [0., 0.]))]));
    {
        let mut top = reg_poly(6, 18., 0., [0., 0.]);
        top[1][0] += 4.;
        top[1][1] -= 2.;
        cases.push(("hex_one_corner_moved", vec![(0., reg_poly(6, 18., 0., [0., 0.])), (25., top)]));
    }
    cases.push(("hex_3sec_turn_lean", vec![(0., reg_poly(6, 20., 0., [0., 0.])), (12., reg_poly(6, 16., 12., [4., 2.])), (26., reg_poly(6, 12., 24., [8., -1.]))]));
    cases.push(("hex_4sec_turn", vec![(0., reg_poly(6, 20., 0., [0., 0.])), (8., reg_poly(6, 15., 10., [0., 0.])), (16., reg_poly(6, 18., -8., [3., 2.])), (24., reg_poly(6, 10., 18., [5., -2.]))]));

    // 21-26: L to another L (different proportions, leaning, turned, one corner moved, 3 and 4 sections)
    cases.push(("l_diff_prop", vec![(0., l_shape(40., 30., 15., 12., 0., [0., 0.])), (25., l_shape(30., 24., 10., 10., 0., [0., 0.]))]));
    cases.push(("l_diff_prop_lean", vec![(0., l_shape(40., 30., 15., 12., 0., [0., 0.])), (25., l_shape(30., 24., 10., 10., 0., [10., -4.]))]));
    cases.push(("l_turn12", vec![(0., l_shape(40., 30., 15., 12., 0., [0., 0.])), (25., l_shape(36., 28., 14., 11., 12., [0., 0.]))]));
    {
        let mut top = l_shape(40., 30., 15., 12., 0., [0., 0.]);
        top[3][0] -= 3.;
        top[3][1] += 2.;
        cases.push(("l_reentrant_corner_moved", vec![(0., l_shape(40., 30., 15., 12., 0., [0., 0.])), (25., top)]));
    }
    cases.push(("l_3sec_lean", vec![(0., l_shape(40., 30., 15., 12., 0., [0., 0.])), (12., l_shape(34., 26., 12., 10., 0., [5., 2.])), (25., l_shape(28., 22., 10., 8., 0., [10., -2.]))]));
    cases.push(("l_4sec_turn", vec![(0., l_shape(40., 30., 15., 12., 0., [0., 0.])), (9., l_shape(36., 28., 14., 11., 6., [2., 0.])), (18., l_shape(32., 25., 12., 9., 14., [4., 2.])), (27., l_shape(26., 20., 10., 8., 20., [6., 1.]))]));

    // 27-30: Pentagon, trapezoid, T-shape, mixed 4-section
    cases.push(("pent_turn20_lean", vec![(0., reg_poly(5, 20., 0., [0., 0.])), (25., reg_poly(5, 15., 20., [6., 3.]))]));
    cases.push(("trap_to_rect", vec![(0., vec![[-20., -10.], [20., -10.], [12., 10.], [-15., 10.]]), (25., rect(20., 16., 0., [3., -2.]))]));
    cases.push(("t_diff_prop_3sec", vec![(0., t_shape(40., 30., 12., 10., 0., [0., 0.])), (12., t_shape(34., 26., 10., 9., 0., [4., 0.])), (25., t_shape(30., 22., 8., 8., 0., [8., 2.]))]));
    cases.push(("sq_4sec_tall_steep", vec![(0., rect(30., 30., 0., [0., 0.])), (1., rect(30., 30., 40., [0., 0.])), (10., rect(20., 14., 20., [5., 0.])), (25., rect(16., 24., 35., [10., -4.]))]));

    assert_eq!(cases.len(), 30);
    let mut engine = MeshEngine::new();
    for (name, rings) in &cases {
        let hand = hand_ruled_volume(rings);
        let solid = Solid::Loft {
            sections: rings.iter().map(|(z, pts)| sec(*z, pts)).collect(),
        };
        let res = engine.build_within(&solid, Duration::from_secs(120));
        writeln!(f, "{name}\t{hand:.12}\t{}", describe_mesh(&res)).unwrap();
    }
}

#[test]
fn df_item3_as_before() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "name\tkind\thand_vol\troute\tvol\tvol_bits\tarea\tarea_bits\tcentre_bits\tsv_val\tsv_err\tvw\tvs\taw\tas\tsc0\tsc_err\tcs\treason").unwrap();

    let mut cases: Vec<(&str, Vec<ProfileSection>, Vec<(f64, Vec<P2>)>, P3, P3, FacePick)> = Vec::new();
    // Helper to add a case from polygon rings (with known top cap pick, side edge pick, and hole pick on top cap or bottom)
    let make_case = |name: &'static str, rings: Vec<(f64, Vec<P2>)>, use_rect: Option<Vec<(f64, f64, f64, P2)>>| {
        let sections: Vec<ProfileSection> = if let Some(rs) = use_rect {
            rs.into_iter().map(|(z, w, h, off)| sec_rect(z, w, h, off)).collect()
        } else {
            rings.iter().map(|(z, p)| sec(*z, p)).collect()
        };
        let last_z = rings.last().unwrap().0;
        let top_pts = &rings.last().unwrap().1;
        let (_, c_top) = poly_area_centroid(top_pts);
        // For L-shape centroid might be near or inside; for all our shapes check an interior point:
        let top_pick_xy = if top_pts.len() == 6 {
            // L shape: bottom-left quadrant is guaranteed inside
            [top_pts[0][0] * 0.5 + top_pts[3][0] * 0.5, top_pts[0][1] * 0.5 + top_pts[3][1] * 0.5]
        } else {
            c_top
        };
        let top_pick = [top_pick_xy[0], top_pick_xy[1], last_z];
        // Pick a side edge midpoint from corner 0 of ring 0 to corner 0 of ring 1
        let a0 = rings[0].1[0];
        let b0 = rings[1].1[0];
        let edge_mid = [0.5 * (a0[0] + b0[0]), 0.5 * (a0[1] + b0[1]), 0.5 * (rings[0].0 + rings[1].0)];
        let hole_pick = FacePick { point: top_pick, normal: [0., 0., 1.] };
        (name, sections, rings, top_pick, edge_mid, hole_pick)
    };

    // 10 agreeing Lofts
    cases.push(make_case("sim_rect_2", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 10., 0., [0., 0.]))], Some(vec![(0., 40., 20., [0., 0.]), (25., 20., 10., [0., 0.])])));
    cases.push(make_case("sim_rect_3", vec![(0., rect(16., 8., 0., [0., 0.])), (12.5, rect(23., 11.5, 0., [0., 0.])), (25., rect(30., 15., 0., [0., 0.]))], Some(vec![(0., 16., 8., [0., 0.]), (12.5, 23., 11.5, [0., 0.]), (25., 30., 15., [0., 0.])])));
    cases.push(make_case("sim_rect_4", vec![(0., rect(16., 8., 0., [0., 0.])), (8., rect(23., 11.5, 0., [0., 0.])), (16., rect(30., 15., 0., [0., 0.])), (24., rect(37., 18.5, 0., [0., 0.]))], Some(vec![(0., 16., 8., [0., 0.]), (8., 23., 11.5, [0., 0.]), (16., 30., 15., [0., 0.]), (24., 37., 18.5, [0., 0.])])));
    cases.push(make_case("sim_rect_3_lean", vec![(0., rect(20., 10., 0., [0., 0.])), (12., rect(26., 13., 0., [5., 0.])), (24., rect(32., 16., 0., [10., 0.]))], Some(vec![(0., 20., 10., [0., 0.]), (12., 26., 13., [5., 0.]), (24., 32., 16., [10., 0.])])));
    cases.push(make_case("prism_rect_2", vec![(0., rect(30., 20., 0., [0., 0.])), (25., rect(30., 20., 0., [0., 0.]))], None));
    cases.push(make_case("prism_sq_3_lean", vec![(0., rect(20., 20., 0., [0., 0.])), (12., rect(20., 20., 0., [4., 2.])), (24., rect(20., 20., 0., [8., 4.]))], None));
    cases.push(make_case("prism_hex_2", vec![(0., reg_poly(6, 15., 0., [0., 0.])), (25., reg_poly(6, 15., 0., [0., 0.]))], None));
    cases.push(make_case("l_sim_2", vec![(0., l_shape(40., 40., 20., 20., 0., [0., 0.])), (25., l_shape(28., 28., 14., 14., 0., [0., 0.]))], None));
    cases.push(make_case("l_sim_3", vec![(0., l_shape(40., 40., 20., 20., 0., [0., 0.])), (12.5, l_shape(32., 32., 16., 16., 0., [0., 0.])), (25., l_shape(24., 24., 12., 12., 0., [0., 0.]))], None));
    cases.push(make_case("l_prism_2_lean", vec![(0., l_shape(30., 30., 10., 10., 0., [0., 0.])), (25., l_shape(30., 30., 10., 10., 0., [5., 0.]))], None));

    // 12 edge cases near the "as before" boundary on 30x30 square over 25 mm
    for (name, dx) in [
        ("edge_corner_1e-12", 1e-12),
        ("edge_corner_1e-10", 1e-10),
        ("edge_corner_1e-9", 1e-9),
        ("edge_corner_1e-8", 1e-8),
        ("edge_corner_1e-6", 1e-6),
    ] {
        let mut top = rect(30., 30., 0., [0., 0.]);
        top[2][0] += dx;
        cases.push(make_case(name, vec![(0., rect(30., 30., 0., [0., 0.])), (25., top)], None));
    }
    for (name, deg) in [
        ("edge_turn_1e-12", 1e-12),
        ("edge_turn_1e-10", 1e-10),
        ("edge_turn_1e-7", 1e-7),
        ("edge_turn_1e-5", 1e-5),
    ] {
        cases.push(make_case(name, vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., deg, [0., 0.]))], None));
    }
    for (name, dw) in [
        ("edge_width_5e-10", 5e-10),
        ("edge_width_1e-9", 1e-9),
        ("edge_width_1e-8", 1e-8),
    ] {
        cases.push(make_case(name, vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30. + dw, 30., 0., [0., 0.]))], None));
    }

    assert_eq!(cases.len(), 22);
    let mut engine = MeshEngine::new();
    for (name, sections, rings, top_pick, edge_mid, hole_pick) in &cases {
        let hand = hand_ruled_volume(rings);
        let loft = Solid::Loft { sections: sections.clone() };
        let shell = Solid::Shell {
            solid: Box::new(loft.clone()),
            thickness: 1.0,
            open: vec![FacePick { point: *top_pick, normal: [0., 0., 1.] }],
        };
        let fillet = Solid::Fillet {
            solid: Box::new(loft.clone()),
            radius: 0.5,
            edges: vec![*edge_mid],
        };
        let chamfer = Solid::Chamfer {
            solid: Box::new(loft.clone()),
            size: 0.5,
            edges: vec![*edge_mid],
        };
        let hole = Solid::Hole {
            solid: Box::new(loft.clone()),
            shape: HoleShape::Straight,
            diameter: 2.0,
            depth: Some(5.0),
            at: *hole_pick,
        };
        for (kind, solid) in [
            ("loft", loft),
            ("shell", shell),
            ("fillet", fillet),
            ("chamfer", chamfer),
            ("hole", hole),
        ] {
            let res = engine.build_within(&solid, Duration::from_secs(120));
            writeln!(f, "{name}\t{kind}\t{hand:.12}\t{}", describe_mesh(&res)).unwrap();
        }
    }
}
