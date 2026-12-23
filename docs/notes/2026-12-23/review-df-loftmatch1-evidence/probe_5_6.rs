// Review DF probe for Item 5 (Far out) and Item 6 (Rows that moved + 4 out-of-step turned squares).
use solid_engine::{
    rounded_within, shown_step, FacePick, MeshEngine, Outline, Plane, Segment, SketchFrame, P2,
};
use solid_model::Document;
use std::io::Write;
use std::time::Duration;

const RISE: f64 = 25.;
const FAR_AT: [f64; 3] = [98765432.1, -61040010.4, 29343210.0];

fn away(k: f64) -> [f64; 3] {
    [
        8192.125 + 61.5 * k,
        -1000.5 - 37.25 * k,
        300.25 + 20.125 * k,
    ]
}

struct Family {
    widths: [f64; 4],
    depths: [f64; 4],
    extra: bool,
}

const FAMILIES: [Family; 4] = [
    Family { widths: [40., 30., 20., 20.], depths: [20., 20., 20., 30.], extra: false },
    Family { widths: [40., 20., 16., 12.], depths: [20., 20., 16., 12.], extra: true },
    Family { widths: [24., 30., 18., 26.], depths: [12., 16., 20., 14.], extra: false },
    Family { widths: [50., 46., 38., 36.], depths: [10., 18., 22., 30.], extra: false },
];

#[derive(Clone, Copy, Debug)]
enum Open {
    Top,
    Bottom,
    Both,
}

fn poly_area(pts: &[P2]) -> f64 {
    let n = pts.len();
    let mut a2 = 0.;
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        a2 += p[0] * q[1] - q[0] * p[1];
    }
    0.5 * a2
}

fn stock_vol(rings: &[(f64, Vec<P2>)]) -> f64 {
    let mut total = 0.;
    for w in rings.windows(2) {
        let ((z0, a), (z1, b)) = (&w[0], &w[1]);
        let n = a.len();
        let mut s = 0.;
        for i in 0..n {
            let j = (i + 1) % n;
            let (a0, a1, b0, b1) = (a[i], a[j], b[i], b[j]);
            s += (a0[0] * a1[1] - a0[1] * a1[0] + b0[0] * b1[1] - b0[1] * b1[0]) / 3.
                + (a0[0] * b1[1] - a0[1] * b1[0] + b0[0] * a1[1] - b0[1] * a1[0]) / 6.;
        }
        total += (z1 - z0) * 0.5 * s;
    }
    total
}

fn build_wall(coords: &[(f64, f64)], sign: f64, t: f64) -> (Vec<(f64, f64, f64)>, Vec<f64>) {
    let mut pieces: Vec<(f64, f64, f64)> = Vec::new();
    let mut crosses = Vec::new();
    for w in coords.windows(2) {
        let ((z0, x0), (z1, x1)) = (w[0], w[1]);
        let m = (x1 - x0) / (z1 - z0);
        let b = x0 - m * z0 - sign * t * m.hypot(1.);
        if let Some(&(_, pm, pb)) = pieces.last() {
            if (m - pm).abs() < 1e-12 {
                continue;
            }
            let zc = (pb - b) / (m - pm);
            crosses.push(zc);
            pieces.push((zc, m, b));
        } else {
            pieces.push((-1e30, m, b));
        }
    }
    (pieces, crosses)
}

fn eval_w(pieces: &[(f64, f64, f64)], z: f64) -> f64 {
    let p = pieces.iter().rev().find(|x| x.0 <= z).unwrap_or(&pieces[0]);
    p.1 * z + p.2
}

fn rect_family_hand(fi: usize, n: usize, lean: f64, k: f64, t: f64, open: Open) -> (f64, f64) {
    let f = &FAMILIES[fi];
    let z_step = k * RISE / (n - 1) as f64;
    let dx_step = k * lean / (n - 1) as f64;
    let mut xl = Vec::new();
    let mut xr = Vec::new();
    let mut yb = Vec::new();
    let mut yt = Vec::new();
    let mut rings = Vec::new();
    for i in 0..n {
        let z = i as f64 * z_step;
        let cx = i as f64 * dx_step;
        let hw = 0.5 * k * f.widths[i];
        let hh = 0.5 * k * f.depths[i];
        xl.push((z, cx - hw));
        xr.push((z, cx + hw));
        yb.push((z, -hh));
        yt.push((z, hh));
        rings.push((z, vec![[cx - hw, -hh], [cx + hw, -hh], [cx + hw, hh], [cx - hw, hh]]));
    }
    let stock = stock_vol(&rings);
    let zlo = match open { Open::Bottom | Open::Both => 0., _ => t };
    let zhi = match open { Open::Top | Open::Both => k * RISE, _ => k * RISE - t };
    let (w_xl, c1) = build_wall(&xl, -1., t);
    let (w_xr, c2) = build_wall(&xr, 1., t);
    let (w_yb, c3) = build_wall(&yb, -1., t);
    let (w_yt, c4) = build_wall(&yt, 1., t);
    let mut stops = vec![zlo, zhi];
    for cs in [c1, c2, c3, c4] {
        for z in cs {
            if z > zlo && z < zhi { stops.push(z); }
        }
    }
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let slice = |z: f64| {
        let w = (eval_w(&w_xr, z) - eval_w(&w_xl, z)).max(0.);
        let h = (eval_w(&w_yt, z) - eval_w(&w_yb, z)).max(0.);
        w * h
    };
    let mut cav = 0.;
    for w in stops.windows(2) {
        let (a, b) = (w[0], w[1]);
        let h = (b - a) / 32.;
        for p in 0..32 {
            let za = a + p as f64 * h;
            let zb = za + h;
            cav += (h / 6.) * (slice(za) + 4. * slice(0.5 * (za + zb)) + slice(zb));
        }
    }
    (stock, stock - cav)
}

fn l_corners(d: [f64; 4], k: f64) -> Vec<P2> {
    let [w, h, nw, nh] = d.map(|x| x * k);
    vec![
        [-w / 2., -h / 2.],
        [w / 2., -h / 2.],
        [w / 2., h / 2. - nh],
        [w / 2. - nw, h / 2. - nh],
        [w / 2. - nw, h / 2.],
        [-w / 2., h / 2.],
    ]
}

fn l_hand(a: [f64; 4], b: [f64; 4], lean: f64, k: f64, t: f64) -> (f64, f64) {
    let h_tot = k * RISE;
    let rings = vec![
        (0., l_corners(a, k)),
        (h_tot, l_corners(b, k).into_iter().map(|p| [p[0] + k * lean, p[1]]).collect()),
    ];
    let stock = stock_vol(&rings);
    let sides = [
        (-k * a[0] / 2., -k * b[0] / 2. + k * lean, -1.),
        (k * a[0] / 2., k * b[0] / 2. + k * lean, 1.),
        (k * (a[0] / 2. - a[2]), k * (b[0] / 2. - b[2] + lean), 1.),
        (-k * a[1] / 2., -k * b[1] / 2., -1.),
        (k * a[1] / 2., k * b[1] / 2., 1.),
        (k * (a[1] / 2. - a[3]), k * (b[1] / 2. - b[3]), 1.),
    ];
    let slice = |z: f64| {
        let [xl, xr, xnv, yb, yt, ynh] = sides.map(|(p, q, sign)| {
            let m = (q - p) / h_tot;
            p + m * z - sign * t * m.hypot(1.)
        });
        if xr <= xl || yt <= yb { return 0.; }
        let x1 = xr.min(xnv);
        let y1 = yt.min(ynh);
        (x1 - xl).max(0.) * (yt - yb) + (xr - xl) * (y1 - yb).max(0.)
            - (x1 - xl).max(0.) * (y1 - yb).max(0.)
    };
    let mut cav = 0.;
    let panels = 64;
    let dh = (h_tot - t) / panels as f64;
    for p in 0..panels {
        let za = t + p as f64 * dh;
        let zb = za + dh;
        cav += (dh / 6.) * (slice(za) + 4. * slice(0.5 * (za + zb)) + slice(zb));
    }
    (stock, stock - cav)
}

fn run_doc(
    engine: &mut MeshEngine,
    f: &mut std::fs::File,
    group: &str,
    name: &str,
    doc_res: Result<(Document, solid_model::ItemId), String>,
    stock: f64,
    hand: f64,
) {
    let (doc, shell) = match doc_res {
        Ok(x) => x,
        Err(e) => {
            writeln!(f, "{group}\t{name}\t{stock:.6}\t{hand:.6}\tDOC_ERR\t0\t0\t0\t0\t0\t{}", e.replace('\t', " ")).unwrap();
            return;
        }
    };
    let saved = Document::from_json(&doc.to_json()).unwrap();
    let solid = saved.tagged_solid_of(shell).unwrap();
    match engine.build_within(&solid, Duration::from_secs(120)) {
        Err(e) => {
            writeln!(
                f,
                "{group}\t{name}\t{stock:.6}\t{hand:.6}\tERR\t0\t0\t0\t0\t0\t{}",
                e.message.replace('\t', " ").replace('\n', " ")
            )
            .unwrap();
        }
        Ok(m) => {
            let sv = m.shown_volume(0.);
            let vw = rounded_within(sv.value, sv.error);
            let vs = shown_step(sv.error);
            let route = if m.exact { "exact" } else { "about" };
            let reason = m.approximation_reason().map(|s| s.replace('\t', " ").replace('\n', " ")).unwrap_or_default();
            writeln!(
                f,
                "{group}\t{name}\t{stock:.6}\t{hand:.6}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{reason}",
                m.volume, sv.value, sv.error, vw, vs
            )
            .unwrap();
        }
    }
}

fn make_family_doc(fi: usize, n: usize, lean: f64, k: f64, at: [f64; 3], t: f64, open: Open) -> Result<(Document, solid_model::ItemId), String> {
    let fam = &FAMILIES[fi];
    let mut doc = Document::new();
    let mut ids = Vec::new();
    let centre = |i: usize| -> [f64; 3] {
        let j = i as f64 / (n - 1) as f64;
        [at[0] + k * lean * j, at[1], at[2] + k * RISE * j]
    };
    for i in 0..n {
        let id = doc.add_sketch_placed(Plane::Xy, centre(i), [0.; 3]).ok_or_else(|| "add_sketch_placed None".to_string())?;
        let (a, b) = (k * fam.widths[i] / 2., k * fam.depths[i] / 2.);
        let mut corners = vec![[-a, -b], [a, -b], [a, b], [-a, b]];
        if fam.extra && i == 0 {
            corners.insert(1, [0., -b]);
        }
        let outline = Outline::Path {
            start: corners[0],
            segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect(),
        };
        doc.try_sketch_add(id, outline).map_err(|e| format!("{e:?}"))?;
        ids.push(id);
    }
    let loft = doc.loft(&ids).map_err(|e| format!("{e:?}"))?;
    let top = FacePick { point: centre(n - 1), normal: [0., 0., 1.] };
    let bot = FacePick { point: centre(0), normal: [0., 0., -1.] };
    let picks = match open {
        Open::Top => vec![top],
        Open::Bottom => vec![bot],
        Open::Both => vec![top, bot],
    };
    let shell = doc.shell_faces(loft, t, picks).ok_or_else(|| "shell_faces None".to_string())?;
    Ok((doc, shell))
}

fn make_l_doc(a: [f64; 4], b: [f64; 4], lean: f64, k: f64, at: [f64; 3], t: f64) -> Result<(Document, solid_model::ItemId), String> {
    let mut doc = Document::new();
    let mut ids = Vec::new();
    for (j, dims) in [(0., a), (1., b)] {
        let id = doc
            .add_sketch_placed(Plane::Xy, [at[0] + k * j * lean, at[1], at[2] + k * j * RISE], [0.; 3])
            .ok_or_else(|| "add_sketch_placed None".to_string())?;
        let corners = l_corners(dims, k);
        doc.try_sketch_add(
            id,
            Outline::Path {
                start: corners[0],
                segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect(),
            },
        )
        .map_err(|e| format!("{e:?}"))?;
        ids.push(id);
    }
    let loft = doc.loft(&ids).map_err(|e| format!("{e:?}"))?;
    let point = [at[0] + k * (lean - b[0] / 4.), at[1] - k * b[1] / 4., at[2] + k * RISE];
    let shell = doc
        .shell(loft, t, Some(FacePick { point, normal: [0., 0., 1.] }))
        .ok_or_else(|| "shell None".to_string())?;
    Ok((doc, shell))
}

fn make_turned_sq_doc(deg: f64, k: f64, at: [f64; 3], t: f64) -> Result<(Document, solid_model::ItemId), String> {
    let side = 30. * k;
    let height = RISE * k;
    let mut doc = Document::new();
    let mut ids = Vec::new();
    for (j, turn) in [(0., 0.), (1., deg.to_radians())] {
        let id = doc
            .add_sketch_placed(Plane::Xy, [at[0], at[1], at[2] + j * height], [0.; 3])
            .ok_or_else(|| "add_sketch_placed None".to_string())?;
        let (s, c) = turn.sin_cos();
        let h = side / 2.;
        let corners: Vec<P2> = [[-h, -h], [h, -h], [h, h], [-h, h]]
            .iter()
            .map(|&[x, y]| [x * c - y * s, x * s + y * c])
            .collect();
        doc.try_sketch_add(
            id,
            Outline::Path {
                start: corners[0],
                segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect(),
            },
        )
        .map_err(|e| format!("{e:?}"))?;
        ids.push(id);
    }
    let loft = doc.loft(&ids).map_err(|e| format!("{e:?}"))?;
    let shell = doc
        .shell(loft, t, Some(FacePick { point: [at[0], at[1], at[2] + height], normal: [0., 0., 1.] }))
        .ok_or_else(|| "shell None".to_string())?;
    Ok((doc, shell))
}

#[test]
fn df_item5_and_item6() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "group\tname\tstock\thand\troute\tmesh_vol\tsv_val\tsv_err\tvw\tvs\treason").unwrap();
    let mut engine = MeshEngine::new();

    // ================= ITEM 5A: 7 rows from r8_far17.txt =================
    {
        let (s, h) = rect_family_hand(0, 4, 0., 100., 0.05, Open::Bottom);
        run_doc(&mut engine, &mut f, "5A", "far17_F0_n4_bot_k100_0.05", make_family_doc(0, 4, 0., 100., FAR_AT, 0.05, Open::Bottom), s, h);
    }
    {
        let (s, h) = rect_family_hand(0, 4, 0., 1000., 0.05, Open::Bottom);
        run_doc(&mut engine, &mut f, "5A", "far17_F0_n4_bot_k1000_0.05", make_family_doc(0, 4, 0., 1000., FAR_AT, 0.05, Open::Bottom), s, h);
    }
    {
        let (s, h) = rect_family_hand(1, 3, 10., 1000., 0.05, Open::Top);
        run_doc(&mut engine, &mut f, "5A", "far17_F1_n3_l10_top_k1000_0.05", make_family_doc(1, 3, 10., 1000., FAR_AT, 0.05, Open::Top), s, h);
    }
    {
        let (s, h) = rect_family_hand(2, 4, 10., 10000., 0.05, Open::Top);
        run_doc(&mut engine, &mut f, "5A", "far17_F2_n4_l10_top_k10000_0.05", make_family_doc(2, 4, 10., 10000., FAR_AT, 0.05, Open::Top), s, h);
    }
    {
        let a = [40., 30., 15., 12.]; let b = [30., 24., 10., 10.];
        let (s, h) = l_hand(a, b, 0., 1000., 0.05);
        run_doc(&mut engine, &mut f, "5A", "far17_L40_l0_k1000_0.05", make_l_doc(a, b, 0., 1000., FAR_AT, 0.05), s, h);
    }
    {
        let a = [36., 28., 12., 10.]; let b = [28., 30., 14., 8.];
        let (s, h) = l_hand(a, b, 10., 1000., 0.05);
        run_doc(&mut engine, &mut f, "5A", "far17_L36_l10_k1000_0.05", make_l_doc(a, b, 10., 1000., FAR_AT, 0.05), s, h);
    }
    {
        let a = [30., 30., 10., 10.];
        let (s, h) = l_hand(a, a, 10., 1., 0.5);
        run_doc(&mut engine, &mut f, "5A", "far17_Leq_l10_k1_0.5", make_l_doc(a, a, 10., 1., FAR_AT, 0.5), s, h);
    }

    // ================= ITEM 5B: 10 Lofts of our own sketched 1 km, 100 km, and ~1e8 mm out =================
    // Note: 1 km = 1e6 mm; 100 km = 1e8 mm (sketch coord cap is ±1e8 mm, so place frame at 9.99e7 or 1e8 - 50).
    let own_far: Vec<(&str, [f64; 3], usize, usize, f64, f64, f64, Open)> = vec![
        ("own_1km_F0_n2_top_0.5",    [1e6, -5e5, 2e5],          0, 2, 10., 1.,  0.5,  Open::Top),
        ("own_1km_F2_n3_both_1.0",   [-1e6, 1e6, -3e5],         2, 3, 10., 10., 1.0,  Open::Both),
        ("own_1km_F3_n4_bot_0.05",   [1.2e6, 0., 8e5],          3, 4, 0.,  10., 0.05, Open::Bottom),
        ("own_10km_F0_n3_top_0.2",   [1e7, -7e6, 4e6],          0, 3, 10., 1.,  0.2,  Open::Top),
        ("own_50km_F2_n4_both_0.5",  [5e7, -3e7, 2e7],          2, 4, 10., 10., 0.5,  Open::Both),
        ("own_100km_F0_n2_top_0.5",  [9.999e7, 0., 0.],         0, 2, 10., 1.,  0.5,  Open::Top),
        ("own_100km_F1_n4_bot_0.05", [9.999e7, -9.999e7, 5e7],  1, 4, 10., 1.,  0.05, Open::Bottom),
    ];
    for (name, at, fi, n, lean, k, t, open) in own_far {
        let (s, h) = rect_family_hand(fi, n, lean, k, t, open);
        run_doc(&mut engine, &mut f, "5B", name, make_family_doc(fi, n, lean, k, at, t, open), s, h);
    }
    // 3 more own far L-lofts at 1 km, 50 km, and ~100 km (1e8 mm) out
    for (name, at, a, b, lean, k, t) in [
        ("own_1km_L_top_0.5",    [1e6, 1e6, 0.],           [40., 30., 15., 12.], [30., 24., 10., 10.], 10., 1.,  0.5),
        ("own_50km_L_top_0.05",  [-5e7, 4e7, -2e7],        [36., 28., 12., 10.], [28., 30., 14., 8.],  10., 10., 0.05),
        ("own_100km_L_top_0.5",  [9.999e7, -9.999e7, 0.],  [40., 30., 15., 12.], [30., 24., 10., 10.], 0.,  1.,  0.5),
    ] {
        let (s, h) = l_hand(a, b, lean, k, t);
        run_doc(&mut engine, &mut f, "5B", name, make_l_doc(a, b, lean, k, at, t), s, h);
    }

    // ================= ITEM 6A: 20 moved rows from r8_sweep_moved.txt =================
    // (a) The 2 that went from in step to refused:
    for (name, open) in [
        ("mov_ref_F1_n3_l10_Top_k1e4_away_0.05", Open::Top),
        ("mov_ref_F1_n3_l10_Both_k1e4_away_0.05", Open::Both),
    ] {
        let (s, h) = rect_family_hand(1, 3, 10., 1e4, 0.05, open);
        run_doc(&mut engine, &mut f, "6A", name, make_family_doc(1, 3, 10., 1e4, away(1e4), 0.05, open), s, h);
    }
    // (b) 4 of the 12 exact rows that are a step coarser:
    for (name, fi, n, lean, k, t, open) in [
        ("mov_ex_F0_n2_Bot_k100_away_260",  0, 2, 0., 100.,  260., Open::Bottom),
        ("mov_ex_F0_n2_Bot_k100_away_0.05", 0, 2, 0., 100.,  0.05, Open::Bottom),
        ("mov_ex_F0_n2_Bot_k1000_away_600", 0, 2, 0., 1000., 600., Open::Bottom),
        ("mov_ex_F2_n2_Top_k100_away_90",   2, 2, 0., 100.,  90.,  Open::Top),
    ] {
        let (s, h) = rect_family_hand(fi, n, lean, k, t, open);
        run_doc(&mut engine, &mut f, "6A", name, make_family_doc(fi, n, lean, k, away(k), t, open), s, h);
    }
    // (c) 14 other moved rows from r8_sweep_moved.txt (mix of family stacked, L cutter, equal-L cutter):
    for (name, fi, n, lean, k, is_away, t, open) in [
        ("mov_F0_n4_l0_Top_k1e6_away_0.05",   0, 4, 0.,  1e6,  true,  0.05,  Open::Top),
        ("mov_F1_n3_l10_Top_k1e3_away_0.05",  1, 3, 10., 1e3,  true,  0.05,  Open::Top),
        ("mov_F1_n3_l10_Top_k1e4_away_0.5",   1, 3, 10., 1e4,  true,  0.5,   Open::Top),
        ("mov_F2_n4_l10_Bot_k1e6_away_0.05",  2, 4, 10., 1e6,  true,  0.05,  Open::Bottom),
        ("mov_F3_n4_l0_Bot_k1e3_away_2600",   3, 4, 0.,  1e3,  true,  2600., Open::Bottom),
        ("mov_F3_n4_l10_Top_k10_away_9",      3, 4, 10., 10.,  true,  9.,    Open::Top),
    ] {
        let at = if is_away { away(k) } else { [0.; 3] };
        let (s, h) = rect_family_hand(fi, n, lean, k, t, open);
        run_doc(&mut engine, &mut f, "6A", name, make_family_doc(fi, n, lean, k, at, t, open), s, h);
    }
    let l40 = ([40., 30., 15., 12.], [30., 24., 10., 10.]);
    let l36 = ([36., 28., 12., 10.], [28., 30., 14., 8.]);
    let leq = ([30., 30., 10., 10.], [30., 30., 10., 10.]);
    for (name, (a, b), lean, k, is_away, t) in [
        ("mov_L40_l0_k1_org_1.3",       l40, 0.,  1.,   false, 1.3),
        ("mov_L40_l0_k10_org_0.05",     l40, 0.,  10.,  false, 0.05),
        ("mov_L40_l0_k100_org_0.05",    l40, 0.,  100., false, 0.05),
        ("mov_L40_l10_k10_away_13",     l40, 10., 10.,  true,  13.),
        ("mov_L36_l10_k1_away_1.3",     l36, 10., 1.,   true,  1.3),
        ("mov_L36_l10_k1000_away_0.05", l36, 10., 1e3,  true,  0.05),
        ("mov_Leq_l10_k10_org_0.05",    leq, 10., 10.,  false, 0.05),
        ("mov_Leq_l10_k1e4_org_0.05",   leq, 10., 1e4,  false, 0.05),
    ] {
        let at = if is_away { away(k) } else { [0.; 3] };
        let (s, h) = l_hand(a, b, lean, k, t);
        run_doc(&mut engine, &mut f, "6A", name, make_l_doc(a, b, lean, k, at, t), s, h);
    }

    // ================= ITEM 6B: The 4 out-of-step turned squares (k=1000, wall=0.5) =================
    for (name, deg, is_away) in [
        ("out_turn_1e-7_k1000_org_0.5",  1e-7, false),
        ("out_turn_1e-7_k1000_away_0.5", 1e-7, true),
        ("out_turn_1e-6_k1000_org_0.5",  1e-6, false),
        ("out_turn_1e-6_k1000_away_0.5", 1e-6, true),
    ] {
        let k = 1000.;
        let t = 0.5;
        let at = if is_away { away(k) } else { [0.; 3] };
        let side = 30. * k;
        let h_tot = RISE * k;
        let stock = side * side * h_tot;
        let hand = stock - (side - 2. * t) * (side - 2. * t) * (h_tot - t);
        run_doc(&mut engine, &mut f, "6B", name, make_turned_sq_doc(deg, k, at, t), stock, hand);
    }
}
