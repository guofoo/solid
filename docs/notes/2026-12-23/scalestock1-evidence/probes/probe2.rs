//! Probe 2 for scalestock1:
//! - Part A: detailed diagnostics + exact Properties text for `minimum` at k = 0.001..10000
//! - Part B: Item 3 side-step shape matrix (plain box, cylinder, box+Hole, box+Fillet,
//!           two boxes face-to-face, two boxes overlapping, box_160, single 14-deg bent prism)
//!           at k = 0.001..10000 (0.1 mm, 1 mm, 10 mm, 100 mm, 1 m, 10 m, 100 m, 1000 m).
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

/// Reproduces app/src/mass_properties.rs + app/src/combine.rs + app/src/refresh.rs word for word
/// for an unplaced (identity world matrix), density=1.0 g/cm^3 settled root item.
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

fn build_minimum(k: f64) -> (Document, ItemId) {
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
    d.sketch_centre_rectangle(
        sk_boss,
        [-5. * k, 35. * k],
        [150. * k, 70. * k],
        None,
        false,
        &[],
    )
    .unwrap();
    let boss = d.extrude(sk_boss, 12. * k).unwrap();
    let stock = d.combine(CombineMode::Union, &[base, boss]).unwrap();
    (d, stock)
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
            // V = 600k + 200k = 800k; A = 44k + 2*(4k+5k+2k) - 2*5k = 44k + 22k - 10k = 56k
            Some((d, u, 800_000. * k.powi(3), 56_000. * k.powi(2)))
        }
        "two_boxes_overlap" => {
            let a = add_box(&mut d, [70. * k, 70. * k, 100. * k], [-15. * k, -15. * k, 0.]);
            let b = add_box(&mut d, [70. * k, 70. * k, 100. * k], [15. * k, 15. * k, 0.]);
            let u = d.combine(CombineMode::Union, &[a, b])?;
            Some((d, u, 820_000. * k.powi(3), 56_400. * k.powi(2)))
        }
        "bent_prism_14deg" => {
            // Single extrusion (no boolean) with the exact same 14.036 deg concave bend as minimum.
            // XZ outline: (-80,0), (80,0), (70,40), (70,52), (-80,52), extruded 140 along Y.
            // Area of XZ = 40*(160+150)/2 + 12*150 = 6200 + 1800 = 8000
            // Perimeter = 160 + sqrt(1700) + 12 + 150 + 52 = 374 + 10*sqrt(17)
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
    let ks = [0.001, 0.01, 0.1, 1.0, 10.0, 100.0, 1000.0, 10000.0];

    // Part A: Detailed diagnostics & Properties text for `minimum`
    let mut fa = std::fs::File::create(format!("{out_dir}/item1_4_diagnostics.txt")).unwrap();
    let stock_v1 = 994_000.0_f64;
    let stock_a1 = 66_680.0 + 1400.0 * 17.0_f64.sqrt();
    for &k in &ks {
        let (d, stock) = build_minimum(k);
        let saved = Document::from_json(&d.to_json()).unwrap();
        let miss = saved.sketch_miss(stock);
        let recipe = saved.tagged_solid_of(stock).unwrap();
        let m = MeshEngine::new()
            .build_within(&recipe, Duration::from_secs(120))
            .unwrap();
        let sv = m.shown_volume(miss);
        let sa = m.shown_area(miss);
        let (measure, mass, note, state) = properties_lines(&m, miss, 1.0);
        let nonplanar: Vec<_> = m
            .face_info
            .iter()
            .enumerate()
            .filter(|(_, f)| f.normal.is_none())
            .map(|(i, f)| format!("face#{i}(area={:.6e}, mid={:?})", f.area, f.middle))
            .collect();
        let hand_v = stock_v1 * k.powi(3);
        let hand_a = stock_a1 * k.powi(2);
        writeln!(fa, "=== k={k} ===").unwrap();
        writeln!(
            fa,
            "route={} reason={:?} tris={} verts={} faces={} nonplanar_faces={:?}",
            if m.exact { "exact" } else { "triangles" },
            m.approximation_reason(),
            m.indices.len() / 3,
            m.positions.len(),
            m.face_info.len(),
            nonplanar
        )
        .unwrap();
        writeln!(
            fa,
            "rawV={:.15e} shownV.val={:.15e} diff(shownV-rawV)={:.6e} shownV.err={:.6e} stepV={:e} handV={:.15e}",
            m.volume, sv.value, sv.value - m.volume, sv.error, shown_step(sv.error), hand_v
        )
        .unwrap();
        writeln!(
            fa,
            "rawA={:.15e} shownA.val={:.15e} diff(shownA-rawA)={:.6e} shownA.err={:.6e} stepA={:e} handA={:.15e}",
            m.area, sa.value, sa.value - m.area, sa.error, shown_step(sa.error), hand_a
        )
        .unwrap();
        writeln!(fa, "  measure    : {measure}").unwrap();
        writeln!(fa, "  body_mass  : {mass}").unwrap();
        writeln!(fa, "  mass_note  : {note}").unwrap();
        writeln!(fa, "  build_state: {state}").unwrap();
        // Dump triangles on non-planar faces for k=0.001, 1000, 10000
        if !m.exact {
            let np_ids: Vec<u32> = m
                .face_info
                .iter()
                .enumerate()
                .filter(|(_, f)| f.normal.is_none())
                .map(|(i, _)| i as u32)
                .collect();
            let np_tris = m.face_of.iter().filter(|f| np_ids.contains(f)).count();
            writeln!(fa, "  nonplanar_tri_count={np_tris}").unwrap();
            for (ti, ((fid, pts), idx)) in m.face_triangles().zip(m.indices.chunks_exact(3)).enumerate() {
                if np_ids.contains(&fid) {
                    let nrms = [0, 1, 2].map(|j| m.normals[idx[j] as usize]);
                    writeln!(
                        fa,
                        "    tri#{ti} f#{fid}: p0=({:.3},{:.3},{:.3}) p1=({:.3},{:.3},{:.3}) p2=({:.3},{:.3},{:.3}) n0=({:.4},{:.4},{:.4}) n1=({:.4},{:.4},{:.4}) n2=({:.4},{:.4},{:.4})",
                        pts[0][0]/k, pts[0][1]/k, pts[0][2]/k,
                        pts[1][0]/k, pts[1][1]/k, pts[1][2]/k,
                        pts[2][0]/k, pts[2][1]/k, pts[2][2]/k,
                        nrms[0][0], nrms[0][1], nrms[0][2],
                        nrms[1][0], nrms[1][1], nrms[1][2],
                        nrms[2][0], nrms[2][1], nrms[2][2],
                    ).unwrap();
                }
            }
        }
    }
    fa.flush().unwrap();

    // Part B: Item 3 side-step shape matrix
    let mut f3 = std::fs::File::create(format!("{out_dir}/item3_side_shapes.tsv")).unwrap();
    writeln!(
        f3,
        "shape\tk\tsize_mm\troute\treason\trawV\tshownV_val\tshiftV_pct\trawA\tshownA_val\twrittenV\twrittenA\terrV\terrA\tstepV\tstepA\thandV\thandA\tmissV_steps\tmissA_steps\trel_rawV\tverdict\tcpu_s"
    )
    .unwrap();

    let shapes = [
        "box_100",
        "box_160",
        "cylinder_100",
        "box_hole",
        "box_fillet",
        "two_boxes_face",
        "two_boxes_face_flush",
        "two_boxes_overlap",
        "bent_prism_14deg",
    ];
    for shape in shapes {
        for &k in &ks {
            let size_mm = if shape == "box_160" || shape == "bent_prism_14deg" {
                160. * k
            } else {
                100. * k
            };
            let Some((d, id, hand_v, hand_a)) = make_side_case(shape, k) else {
                writeln!(f3, "{shape}\t{k}\t{size_mm}\tno-doc\tmodel refused\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\tno-doc\t0").unwrap();
                continue;
            };
            let miss = d.sketch_miss(id);
            let Some(recipe) = d.tagged_solid_of(id) else {
                writeln!(f3, "{shape}\t{k}\t{size_mm}\tno-solid\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\tno-solid\t0").unwrap();
                continue;
            };
            let t0 = cpu_secs();
            let res = MeshEngine::new().build_within(&recipe, Duration::from_secs(120));
            let dt = cpu_secs() - t0;
            match res {
                Err(e) => {
                    writeln!(
                        f3,
                        "{shape}\t{k}\t{size_mm}\trefused\t{}\t\t\t\t\t\t\t\t\t\t\t\t{hand_v:.12e}\t{hand_a:.12e}\t\t\t\trefused\t{dt:.3}",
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
                    let miss_v = wv_num
                        .map(|w| format!("{:.4}", (w - hand_v) / step_v))
                        .unwrap_or_else(|| "unavail".into());
                    let miss_a = wa_num
                        .map(|w| format!("{:.4}", (w - hand_a) / step_a))
                        .unwrap_or_else(|| "unavail".into());
                    let shift_pct = (sv.value - m.volume) / hand_v * 100.;
                    let rel_raw = (m.volume - hand_v) / hand_v;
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
                        (None, Some(wa)) => {
                            if (wa - hand_a).abs() > step_a + 1e-12 * step_a {
                                "WRONG-A"
                            } else {
                                "vol-unavail"
                            }
                        }
                        _ => "unavailable",
                    };
                    writeln!(
                        f3,
                        "{shape}\t{k}\t{size_mm}\t{route}\t{reason}\t{:.12e}\t{:.12e}\t{shift_pct:.4}%\t{:.12e}\t{:.12e}\t{wv_txt}\t{wa_txt}\t{:.6e}\t{:.6e}\t{step_v:e}\t{step_a:e}\t{hand_v:.12e}\t{hand_a:.12e}\t{miss_v}\t{miss_a}\t{rel_raw:.6e}\t{verdict}\t{dt:.3}",
                        m.volume, sv.value, m.area, sa.value, sv.error, sa.error
                    )
                    .unwrap();
                }
            }
            f3.flush().unwrap();
        }
    }
}
