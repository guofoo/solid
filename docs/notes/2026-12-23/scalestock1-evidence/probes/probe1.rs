//! Probe 1 for scalestock1: Item 1 (scale sweep k=0.001..10000) and Item 2 (base/boss/union/literal).
use solid_engine::{shown_step, Bounded, Mesh, MeshEngine, Outline, Plane, Segment, SMALLEST_LENGTH};
use solid_model::{CombineMode, Document, ItemId};
use std::io::Write;
use std::time::Duration;

fn show_number(v: f64) -> String {
    if v.abs() < SMALLEST_LENGTH {
        return "0".into();
    }
    let text = if v.abs() < 0.0005 {
        format!("{v:.6}")
    } else {
        format!("{v:.3}")
    };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn measure_text(m: Bounded, span: Option<f64>) -> Option<String> {
    m.readable(span).map(show_number)
}

fn cpu_secs() -> f64 {
    let mut ru: [i64; 18] = [0; 18];
    extern "C" {
        fn getrusage(who: i32, usage: *mut i64) -> i32;
    }
    unsafe { getrusage(0, ru.as_mut_ptr()) };
    (ru[0] as f64 + (ru[1] & 0xffff_ffff) as f64 * 1e-6)
        + (ru[2] as f64 + (ru[3] & 0xffff_ffff) as f64 * 1e-6)
}

fn build_minimum(k: f64, use_centre_rect: bool) -> (Document, ItemId, ItemId, ItemId) {
    let mut d = Document::new();
    // Base: XZ polygon at y = -70*k, extruded +140*k along +Y.
    let sk_base = d
        .add_sketch_placed(Plane::Xz, [0., -70. * k, 0.], [0.; 3])
        .unwrap();
    let pts = [[-80., 0.], [80., 0.], [70., 40.], [-80., 40.]];
    let uv: Vec<[f64; 2]> = pts.iter().map(|q| [k * q[0], -k * q[1]]).collect();
    d.sketch_add(
        sk_base,
        Outline::Path {
            start: uv[0],
            segments: uv[1..].iter().map(|&to| Segment::Line { to }).collect(),
        },
    )
    .unwrap();
    let base = d.extrude(sk_base, 140. * k).unwrap();

    // Boss: XY rect at z = 40*k, centre (-5*k, 35*k), size (150*k, 70*k), extruded +12*k.
    let sk_boss = d
        .add_sketch_placed(Plane::Xy, [0., 0., 40. * k], [0.; 3])
        .unwrap();
    if use_centre_rect {
        d.sketch_centre_rectangle(
            sk_boss,
            [-5. * k, 35. * k],
            [150. * k, 70. * k],
            None,
            false,
            &[],
        )
        .unwrap();
    } else {
        d.sketch_add(
            sk_boss,
            Outline::Rect {
                center: [-5. * k, 35. * k],
                size: [150. * k, 70. * k],
            },
        )
        .unwrap();
    }
    let boss = d.extrude(sk_boss, 12. * k).unwrap();
    let stock = d.combine(CombineMode::Union, &[base, boss]).unwrap();
    (d, base, boss, stock)
}

fn build_literal_1000() -> (Document, ItemId, ItemId, ItemId) {
    let mut d = Document::new();
    let sk_base = d
        .add_sketch_placed(Plane::Xz, [0., -70000., 0.], [0.; 3])
        .unwrap();
    d.sketch_add(
        sk_base,
        Outline::Path {
            start: [-80000., 0.],
            segments: vec![
                Segment::Line { to: [80000., 0.] },
                Segment::Line { to: [70000., -40000.] },
                Segment::Line { to: [-80000., -40000.] },
            ],
        },
    )
    .unwrap();
    let base = d.extrude(sk_base, 140000.).unwrap();

    let sk_boss = d
        .add_sketch_placed(Plane::Xy, [0., 0., 40000.], [0.; 3])
        .unwrap();
    d.sketch_centre_rectangle(
        sk_boss,
        [-5000., 35000.],
        [150000., 70000.],
        None,
        false,
        &[],
    )
    .unwrap();
    let boss = d.extrude(sk_boss, 12000.).unwrap();
    let stock = d.combine(CombineMode::Union, &[base, boss]).unwrap();
    (d, base, boss, stock)
}

fn build_literal_0001() -> (Document, ItemId, ItemId, ItemId) {
    let mut d = Document::new();
    let sk_base = d
        .add_sketch_placed(Plane::Xz, [0., -0.07, 0.], [0.; 3])
        .unwrap();
    d.sketch_add(
        sk_base,
        Outline::Path {
            start: [-0.08, 0.],
            segments: vec![
                Segment::Line { to: [0.08, 0.] },
                Segment::Line { to: [0.07, -0.04] },
                Segment::Line { to: [-0.08, -0.04] },
            ],
        },
    )
    .unwrap();
    let base = d.extrude(sk_base, 0.14).unwrap();

    let sk_boss = d
        .add_sketch_placed(Plane::Xy, [0., 0., 0.04], [0.; 3])
        .unwrap();
    d.sketch_centre_rectangle(
        sk_boss,
        [-0.005, 0.035],
        [0.15, 0.07],
        None,
        false,
        &[],
    )
    .unwrap();
    let boss = d.extrude(sk_boss, 0.012).unwrap();
    let stock = d.combine(CombineMode::Union, &[base, boss]).unwrap();
    (d, base, boss, stock)
}

fn tri_volume(m: &Mesh) -> f64 {
    let mut six = 0.;
    for (_, [a, b, c]) in m.face_triangles() {
        six += a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0]);
    }
    six / 6.
}

fn inspect(
    out: &mut std::fs::File,
    label: &str,
    k: f64,
    doc: &Document,
    id: ItemId,
    hand_v: f64,
    hand_a: f64,
) {
    let miss = doc.sketch_miss(id);
    let recipe = doc.tagged_solid_of(id).expect("tagged_solid_of");
    let t0 = cpu_secs();
    let res = MeshEngine::new().build_within(&recipe, Duration::from_secs(120));
    let dt = cpu_secs() - t0;
    match res {
        Err(e) => {
            writeln!(
                out,
                "{label}\t{k}\trefused\t{}\t\t\t\t\t\t\t\t\t\t\t\t\t\t{miss:.3e}\t{dt:.3}",
                e.message.replace(['\t', '\n'], " ")
            )
            .unwrap();
        }
        Ok(m) => {
            let route = if m.exact { "exact" } else { "triangles" };
            let reason = m
                .approximation_reason()
                .unwrap_or("")
                .replace(['\t', '\n'], " ");
            let sv = m.shown_volume(miss);
            let sa = m.shown_area(miss);
            let step_v = shown_step(sv.error);
            let step_a = shown_step(sa.error);
            let wv_txt = measure_text(sv, None).unwrap_or_else(|| "unavailable".into());
            let wa_txt = measure_text(sa, None).unwrap_or_else(|| "unavailable".into());
            let wv_num = sv.readable(None);
            let wa_num = sa.readable(None);
            let miss_v_steps = wv_num
                .map(|w| format!("{:.4}", (w - hand_v) / step_v))
                .unwrap_or_else(|| "unavail".into());
            let miss_a_steps = wa_num
                .map(|w| format!("{:.4}", (w - hand_a) / step_a))
                .unwrap_or_else(|| "unavail".into());
            let rel_v = (m.volume - hand_v) / hand_v;
            let rel_a = (m.area - hand_a) / hand_a;
            let verdict = match (wv_num, wa_num) {
                (Some(wv), Some(wa)) => {
                    let v_out = (wv - hand_v).abs() > step_v + 1e-12 * step_v;
                    let a_out = (wa - hand_a).abs() > step_a + 1e-12 * step_a;
                    if v_out || a_out {
                        "WRONG"
                    } else if step_v > 1e-3 || step_a > 1e-3 || !m.exact {
                        "coarse-true"
                    } else {
                        "exact-true"
                    }
                }
                _ => "unavailable",
            };
            let tv = tri_volume(&m);
            writeln!(
                out,
                "{label}\t{k}\t{route}\t{reason}\t{:.12e}\t{:.12e}\t{wv_txt}\t{wa_txt}\t{:.6e}\t{:.6e}\t{step_v:e}\t{step_a:e}\t{:.12e}\t{:.12e}\t{miss_v_steps}\t{miss_a_steps}\t{rel_v:.6e}\t{rel_a:.6e}\t{:.12e}\t{miss:.3e}\t{verdict}\t{dt:.3}",
                m.volume, m.area, sv.error, sa.error, hand_v, hand_a, tv
            )
            .unwrap();
        }
    }
    out.flush().unwrap();
}

fn main() {
    let out_dir = std::env::var("SCALESTOCK_OUT")
        .unwrap_or_else(|_| "/private/tmp/claude-501/s/283008210176/scratchpad/agy/scalestock1/tables".into());
    std::fs::create_dir_all(&out_dir).unwrap();

    let base_v1 = 868_000.0_f64;
    let base_a1 = 61_400.0 + 1400.0 * 17.0_f64.sqrt();
    let boss_v1 = 126_000.0_f64;
    let boss_a1 = 26_280.0_f64;
    let stock_v1 = 994_000.0_f64;
    let stock_a1 = 66_680.0 + 1400.0 * 17.0_f64.sqrt();

    let ks = [0.001, 0.01, 0.1, 1.0, 10.0, 100.0, 1000.0, 10000.0];

    let mut f1 = std::fs::File::create(format!("{out_dir}/item1_scale_sweep.tsv")).unwrap();
    writeln!(
        f1,
        "label\tk\troute\treason\trawV\trawA\twrittenV\twrittenA\terrV\terrA\tstepV\tstepA\thandV\thandA\tmissV_steps\tmissA_steps\trelV\trelA\ttriV\tsketch_miss\tverdict\tcpu_s"
    )
    .unwrap();

    for &k in &ks {
        let (d, _base, _boss, stock) = build_minimum(k, true);
        // Also test round-tripped JSON document (like review_dv did)
        let saved = Document::from_json(&d.to_json()).unwrap();
        inspect(
            &mut f1,
            "minimum_stock",
            k,
            &saved,
            stock,
            stock_v1 * k.powi(3),
            stock_a1 * k.powi(2),
        );
    }

    let mut f2 = std::fs::File::create(format!("{out_dir}/item2_parts_and_docs.tsv")).unwrap();
    writeln!(
        f2,
        "label\tk\troute\treason\trawV\trawA\twrittenV\twrittenA\terrV\terrA\tstepV\tstepA\thandV\thandA\tmissV_steps\tmissA_steps\trelV\trelA\ttriV\tsketch_miss\tverdict\tcpu_s"
    )
    .unwrap();

    for &k in &ks {
        let (d, base, boss, stock) = build_minimum(k, true);
        inspect(&mut f2, "base_alone", k, &d, base, base_v1 * k.powi(3), base_a1 * k.powi(2));
        inspect(&mut f2, "boss_alone", k, &d, boss, boss_v1 * k.powi(3), boss_a1 * k.powi(2));
        inspect(&mut f2, "joined_live", k, &d, stock, stock_v1 * k.powi(3), stock_a1 * k.powi(2));
    }

    // Plain Outline::Rect without centre_rectangle constraint
    for &k in &[0.001, 1.0, 1000.0, 10000.0] {
        let (d, base, boss, stock) = build_minimum(k, false);
        inspect(&mut f2, "plainrect_boss", k, &d, boss, boss_v1 * k.powi(3), boss_a1 * k.powi(2));
        inspect(&mut f2, "plainrect_joined", k, &d, stock, stock_v1 * k.powi(3), stock_a1 * k.powi(2));
        let _ = base;
    }

    // Literal hand-drawn documents (no k multiplier)
    {
        let (d, base, boss, stock) = build_literal_1000();
        inspect(&mut f2, "literal1000_base", 1000., &d, base, base_v1 * 1e9, base_a1 * 1e6);
        inspect(&mut f2, "literal1000_boss", 1000., &d, boss, boss_v1 * 1e9, boss_a1 * 1e6);
        inspect(&mut f2, "literal1000_joined", 1000., &d, stock, stock_v1 * 1e9, stock_a1 * 1e6);
    }
    {
        let (d, base, boss, stock) = build_literal_0001();
        inspect(&mut f2, "literal0001_base", 0.001, &d, base, base_v1 * 1e-9, base_a1 * 1e-6);
        inspect(&mut f2, "literal0001_boss", 0.001, &d, boss, boss_v1 * 1e-9, boss_a1 * 1e-6);
        inspect(&mut f2, "literal0001_joined", 0.001, &d, stock, stock_v1 * 1e-9, stock_a1 * 1e-6);
    }
}
