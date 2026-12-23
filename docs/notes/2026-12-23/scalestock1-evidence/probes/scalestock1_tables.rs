//! Clean final table generator for scalestock1 (Items 1, 2, 3, and 4).
//! Runs single-threaded with MeshEngine::build_within(..., 120s) and bounded loops.
use solid_engine::{
    shown_step, Bounded, FacePick, Mesh, MeshEngine, Outline, Plane, Segment, SMALLEST_LENGTH,
};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::f64::consts::PI;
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

fn properties_lines(m: &Mesh, miss: f64, density: f64) -> (String, String, String, String) {
    let size = m.shown_size(miss);
    let vol = m.shown_volume(miss);
    let area = m.shown_area(miss);
    let centre = m.shown_centre(miss);

    let [sx, sy, sz] = size.map(|s| measure_text(s, None).unwrap_or_else(|| "—".into()));
    let prefix = if m.exact { "" } else { "about " };
    let v_str = match measure_text(vol, None) {
        Some(v) if m.exact => format!("volume {v} mm3"),
        Some(v) => format!("about {v} mm3"),
        None => "volume unavailable".into(),
    };
    let measure = format!("{prefix}{sx} x {sy} x {sz} mm, {v_str}");

    let has_vol = vol.readable(None).is_some();
    let has_area = area.readable(None).is_some();

    let body_mass = if !has_vol {
        String::new()
    } else {
        let grams = (vol.value / 1000.) * density;
        if !grams.is_finite() {
            "Mass is outside the display range".into()
        } else {
            let error = vol.error / 1000. * density.abs();
            let (value, error, unit) = if grams > 1000. {
                (grams / 1000., error / 1000., "kg")
            } else {
                (grams, error, "g")
            };
            match measure_text(Bounded { value, error }, None) {
                Some(mass) => format!("Mass {}{mass} {unit}", if m.exact { "" } else { "about " }),
                None => String::new(),
            }
        }
    };

    let mass_note = if !has_vol && (m.exact || !has_area) {
        String::new()
    } else {
        let suffix = if m.exact { "" } else { " (approximate)" };
        let a_str = match measure_text(area, None) {
            Some(v) if m.exact => format!("area {v} mm2"),
            Some(v) => format!("about {v} mm2"),
            None => "area unavailable".into(),
        };
        if !has_vol {
            format!("{a_str}{suffix}")
        } else {
            let reach = centre.0.iter().fold(0., |r: f64, c| r.max(c.abs()));
            let coords = [0, 1, 2].map(|i| {
                let err = centre.1 + f64::EPSILON * (centre.0[i].abs() + 4. * reach);
                let mut axis = [0.; 3];
                axis[i] = 1.;
                let span = if m.exact {
                    f64::INFINITY
                } else {
                    m.shown_span(axis)
                };
                measure_text(Bounded { value: centre.0[i], error: err }, Some(span))
            });
            if coords.iter().all(Option::is_none) {
                format!("{a_str}, centre unavailable{suffix}")
            } else {
                let [cx, cy, cz] = coords.map(|v| v.unwrap_or_else(|| "—".into()));
                format!("{a_str}, centre ({cx}, {cy}, {cz}){suffix}")
            }
        }
    };

    let build_state = match m.approximation_reason() {
        Some(r) => format!("approximate: {r}"),
        None => String::new(),
    };

    (measure, body_mass, mass_note, build_state)
}

fn build_minimum(k: f64, use_centre_rect: bool) -> (Document, ItemId, ItemId, ItemId) {
    let mut d = Document::new();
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

fn write_row(
    out: &mut std::fs::File,
    label: &str,
    k: f64,
    doc: &Document,
    id: ItemId,
    hand_v: f64,
    hand_a: f64,
) -> Option<Mesh> {
    let miss = doc.sketch_miss(id);
    let recipe = doc.tagged_solid_of(id).expect("tagged_solid_of");
    let t0 = cpu_secs();
    let res = MeshEngine::new().build_within(&recipe, Duration::from_secs(120));
    let dt = cpu_secs() - t0;
    match res {
        Err(e) => {
            writeln!(
                out,
                "{label}\t{k}\trefused\t{}\t\t\t\t\t\t\t\t\t\t\t\t\t{hand_v:.12e}\t{hand_a:.12e}\t\t\trefused\t{dt:.3}",
                e.message.replace(['\t', '\n'], " ")
            )
            .unwrap();
            out.flush().unwrap();
            None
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
            let wv_txt = measure_text(sv, None);
            let wa_txt = measure_text(sa, None);
            let wv_parsed: Option<f64> = wv_txt.as_deref().and_then(|s| s.parse().ok());
            let wa_parsed: Option<f64> = wa_txt.as_deref().and_then(|s| s.parse().ok());
            let miss_v_steps = wv_parsed
                .map(|w| format!("{:+.4}", (w - hand_v) / step_v))
                .unwrap_or_else(|| "unavail".into());
            let miss_a_steps = wa_parsed
                .map(|w| format!("{:+.4}", (w - hand_a) / step_a))
                .unwrap_or_else(|| "unavail".into());
            let shift_pct = (sv.value - m.volume) / hand_v * 100.;
            let verdict = match (wv_parsed, wa_parsed) {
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
                (None, Some(wa)) => {
                    if (wa - hand_a).abs() > step_a + 1e-12 * step_a {
                        "WRONG-A"
                    } else {
                        "vol-unavail"
                    }
                }
                _ => "unavailable",
            };
            let wv_col = wv_txt.unwrap_or_else(|| "unavailable".into());
            let wa_col = wa_txt.unwrap_or_else(|| "unavailable".into());
            let wv_pref = if m.exact || wv_col == "unavailable" {
                wv_col
            } else {
                format!("about {wv_col}")
            };
            let wa_pref = if m.exact || wa_col == "unavailable" {
                wa_col
            } else {
                format!("about {wa_col}")
            };
            writeln!(
                out,
                "{label}\t{k}\t{route}\t{reason}\t{:.12e}\t{:.12e}\t{shift_pct:+.4}%\t{:.12e}\t{:.12e}\t{wv_pref}\t{wa_pref}\t{:.6e}\t{:.6e}\t{step_v:e}\t{step_a:e}\t{hand_v:.12e}\t{hand_a:.12e}\t{miss_v_steps}\t{miss_a_steps}\t{verdict}\t{dt:.3}",
                m.volume, sv.value, m.area, sa.value, sv.error, sa.error
            )
            .unwrap();
            out.flush().unwrap();
            Some((*m).clone())
        }
    }
}

fn add_box(d: &mut Document, size: [f64; 3], pos: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(
        b,
        Shape::Box {
            width: size[0],
            height: size[1],
            depth: size[2],
        },
    );
    d.set_position(b, pos);
    b
}

fn make_side_case(kind: &str, k: f64) -> Option<(Document, ItemId, f64, f64)> {
    let mut d = Document::new();
    match kind {
        "box_100" => {
            let s = 100. * k;
            let b = add_box(&mut d, [s, s, s], [0., 0., 0.]);
            Some((d, b, s.powi(3), 6. * s.powi(2)))
        }
        "box_160" => {
            let b = add_box(&mut d, [160. * k, 140. * k, 40. * k], [0., 0., 0.]);
            Some((d, b, 896_000. * k.powi(3), 68_800. * k.powi(2)))
        }
        "cylinder_100" => {
            let c = d.add(ShapeKind::Cylinder);
            let r = 50. * k;
            let h = 100. * k;
            d.set_shape(c, Shape::Cylinder { radius: r, height: h });
            d.set_position(c, [0., 0., 0.]);
            Some((d, c, PI * r * r * h, 2. * PI * r * (r + h)))
        }
        "box_hole" => {
            let s = 100. * k;
            let b = add_box(&mut d, [s, s, s], [0., 0., 0.]);
            let r = 15. * k;
            let h = d.hole(
                b,
                2. * r,
                None,
                FacePick {
                    point: [0., s / 2., 0.],
                    normal: [0., 1., 0.],
                },
            )?;
            let v = s.powi(3) - PI * r * r * s;
            let a = 6. * s * s - 2. * PI * r * r + 2. * PI * r * s;
            Some((d, h, v, a))
        }
        "box_fillet" => {
            let s = 100. * k;
            let b = add_box(&mut d, [s, s, s], [0., 0., 0.]);
            let r = 10. * k;
            let f = d.fillet(b, r, vec![[s / 2., s / 2., 0.]])?;
            let v = s.powi(3) - (1. - PI / 4.) * r * r * s;
            let a = 6. * s * s - 2. * r * s + (PI / 2.) * r * s - 2. * (1. - PI / 4.) * r * r;
            Some((d, f, v, a))
        }
        "two_boxes_face" => {
            let a = add_box(&mut d, [100. * k, 60. * k, 100. * k], [0., -30. * k, 0.]);
            let b = add_box(&mut d, [60. * k, 40. * k, 60. * k], [0., 20. * k, 0.]);
            let u = d.combine(CombineMode::Union, &[a, b])?;
            Some((d, u, 744_000. * k.powi(3), 53_600. * k.powi(2)))
        }
        "two_boxes_face_flush" => {
            let a = add_box(&mut d, [100. * k, 60. * k, 100. * k], [0., -30. * k, 0.]);
            let b = add_box(&mut d, [100. * k, 40. * k, 50. * k], [0., 20. * k, 25. * k]);
            let u = d.combine(CombineMode::Union, &[a, b])?;
            Some((d, u, 800_000. * k.powi(3), 56_000. * k.powi(2)))
        }
        "two_boxes_overlap" => {
            let a = add_box(&mut d, [70. * k, 70. * k, 100. * k], [-15. * k, -15. * k, 0.]);
            let b = add_box(&mut d, [70. * k, 70. * k, 100. * k], [15. * k, 15. * k, 0.]);
            let u = d.combine(CombineMode::Union, &[a, b])?;
            Some((d, u, 820_000. * k.powi(3), 56_400. * k.powi(2)))
        }
        "bent_prism_14deg" => {
            let sk = d
                .add_sketch_placed(Plane::Xz, [0., -70. * k, 0.], [0.; 3])
                .unwrap();
            let pts = [[-80., 0.], [80., 0.], [70., 40.], [70., 52.], [-80., 52.]];
            let uv: Vec<[f64; 2]> = pts.iter().map(|q| [k * q[0], -k * q[1]]).collect();
            d.sketch_add(
                sk,
                Outline::Path {
                    start: uv[0],
                    segments: uv[1..].iter().map(|&to| Segment::Line { to }).collect(),
                },
            )
            .unwrap();
            let p = d.extrude(sk, 140. * k)?;
            let v = 8000. * 140. * k.powi(3);
            let a = (2. * 8000. + (374. + 10. * 17.0_f64.sqrt()) * 140.) * k.powi(2);
            Some((d, p, v, a))
        }
        _ => None,
    }
}

fn main() {
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/scalestock1/tables";
    std::fs::create_dir_all(out_dir).unwrap();
    let hdr = "label\tk\troute\treason\trawV\tshownV_val\tshiftV_pct\trawA\tshownA_val\twrittenV\twrittenA\terrV\terrA\tstepV\tstepA\thandV\thandA\tmissV_steps\tmissA_steps\tverdict\tcpu_s";

    let base_v1 = 868_000.0_f64;
    let base_a1 = 61_400.0 + 1400.0 * 17.0_f64.sqrt();
    let boss_v1 = 126_000.0_f64;
    let boss_a1 = 26_280.0_f64;
    let stock_v1 = 994_000.0_f64;
    let stock_a1 = 66_680.0 + 1400.0 * 17.0_f64.sqrt();
    let ks = [0.001, 0.01, 0.1, 1.0, 10.0, 100.0, 1000.0, 10000.0];

    let mut f1 = std::fs::File::create(format!("{out_dir}/item1_scale_sweep.tsv")).unwrap();
    writeln!(f1, "{hdr}").unwrap();
    let mut f4 = std::fs::File::create(format!("{out_dir}/item4_properties_wording.txt")).unwrap();

    for &k in &ks {
        let (d, _, _, stock) = build_minimum(k, true);
        let saved = Document::from_json(&d.to_json()).unwrap();
        let miss = saved.sketch_miss(stock);
        if let Some(m) = write_row(
            &mut f1,
            "minimum_stock",
            k,
            &saved,
            stock,
            stock_v1 * k.powi(3),
            stock_a1 * k.powi(2),
        ) {
            let (measure, mass, note, state) = properties_lines(&m, miss, 1.0);
            writeln!(f4, "=== minimum_stock k={k} ===").unwrap();
            writeln!(f4, "measure    : {measure}").unwrap();
            writeln!(f4, "body_mass  : {mass}").unwrap();
            writeln!(f4, "mass_note  : {note}").unwrap();
            writeln!(f4, "build_state: {state}").unwrap();
        }
    }

    let mut f2 = std::fs::File::create(format!("{out_dir}/item2_parts_and_docs.tsv")).unwrap();
    writeln!(f2, "{hdr}").unwrap();
    for &k in &ks {
        let (d, base, boss, stock) = build_minimum(k, true);
        write_row(&mut f2, "base_alone", k, &d, base, base_v1 * k.powi(3), base_a1 * k.powi(2));
        write_row(&mut f2, "boss_alone", k, &d, boss, boss_v1 * k.powi(3), boss_a1 * k.powi(2));
        write_row(&mut f2, "joined_live", k, &d, stock, stock_v1 * k.powi(3), stock_a1 * k.powi(2));
    }
    for &k in &[0.001, 1.0, 1000.0, 10000.0] {
        let (d, _, boss, stock) = build_minimum(k, false);
        write_row(&mut f2, "plainrect_boss", k, &d, boss, boss_v1 * k.powi(3), boss_a1 * k.powi(2));
        write_row(&mut f2, "plainrect_joined", k, &d, stock, stock_v1 * k.powi(3), stock_a1 * k.powi(2));
    }
    {
        let (d, base, boss, stock) = build_literal_1000();
        write_row(&mut f2, "literal1000_base", 1000., &d, base, base_v1 * 1e9, base_a1 * 1e6);
        write_row(&mut f2, "literal1000_boss", 1000., &d, boss, boss_v1 * 1e9, boss_a1 * 1e6);
        write_row(&mut f2, "literal1000_joined", 1000., &d, stock, stock_v1 * 1e9, stock_a1 * 1e6);
    }
    {
        let (d, base, boss, stock) = build_literal_0001();
        write_row(&mut f2, "literal0001_base", 0.001, &d, base, base_v1 * 1e-9, base_a1 * 1e-6);
        write_row(&mut f2, "literal0001_boss", 0.001, &d, boss, boss_v1 * 1e-9, boss_a1 * 1e-6);
        write_row(&mut f2, "literal0001_joined", 0.001, &d, stock, stock_v1 * 1e-9, stock_a1 * 1e-6);
    }

    let mut f3 = std::fs::File::create(format!("{out_dir}/item3_side_shapes.tsv")).unwrap();
    writeln!(f3, "{hdr}").unwrap();
    for shape in [
        "box_100",
        "box_160",
        "cylinder_100",
        "box_hole",
        "box_fillet",
        "two_boxes_face",
        "two_boxes_face_flush",
        "two_boxes_overlap",
        "bent_prism_14deg",
    ] {
        for &k in &ks {
            let Some((d, id, hv, ha)) = make_side_case(shape, k) else { continue };
            write_row(&mut f3, shape, k, &d, id, hv, ha);
        }
    }
    println!("scalestock1_tables: 8 + 38 + 72 = 118 builds completed");
}
