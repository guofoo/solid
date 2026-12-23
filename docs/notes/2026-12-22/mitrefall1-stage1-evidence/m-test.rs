use solid_engine::{FacePick, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Kind, Shape, ShapeKind};
use std::fs;
use std::time::Duration;

fn rect_sketch(d: &mut Document, z: f64, center: [f64; 2], size: [f64; 2]) -> ItemId {
    let sk = d
        .add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3])
        .unwrap();
    d.sketch_centre_rectangle(sk, center, size, None, false, &[])
        .unwrap();
    sk
}

fn poly_sketch(d: &mut Document, plane: Plane, pos: [f64; 3], pts: &[[f64; 2]]) -> ItemId {
    let sk = d.add_sketch_placed(plane, pos, [0.; 3]).unwrap();
    d.sketch_add(
        sk,
        Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        },
    )
    .unwrap();
    sk
}

fn add_draft_rect(d: &mut Document, size: [f64; 2], h: f64, k: f64) -> ItemId {
    let sk = rect_sketch(d, 0., [0., 0.], size);
    let b = d.extrude(sk, h).unwrap();
    if k != 0. {
        d.set_extrude_draft(b, k.atan().to_degrees()).unwrap();
    }
    b
}

fn add_rib_xz(
    d: &mut Document,
    base: ItemId,
    z: f64,
    x0: f64,
    x1: f64,
    h: f64,
    thick: f64,
) -> ItemId {
    let sk = d.add_sketch(Plane::Xz);
    let p = |u, hh: f64| [u, -hh];
    d.sketch_add_path(
        sk,
        p(x0, z),
        &[p(x0, z + h), p(x1, z + h), p(x1, z)].map(|to| Segment::Line { to }),
        &[],
    )
    .unwrap();
    d.commit_built_section(
        d.revision(),
        &Kind::Rib {
            source: base,
            sketch: sk,
            thickness: thick,
            flipped: false,
        },
    )
    .unwrap()
}

fn add_boss_or_pocket(
    d: &mut Document,
    base: ItemId,
    z: f64,
    center: [f64; 2],
    size: [f64; 2],
    height: f64,
    cut: bool,
) -> ItemId {
    let sk = rect_sketch(d, z, center, size);
    let tool = d.extrude(sk, if cut { -height } else { height }).unwrap();
    d.combine(
        if cut {
            CombineMode::Cut
        } else {
            CombineMode::Union
        },
        &[base, tool],
    )
    .unwrap()
}
fn frustum_va(
    w0: f64,
    d0: f64,
    kx: f64,
    ky: f64,
    h: f64,
    u: f64,
    bevel: f64,
) -> (f64, f64, f64, f64) {
    let sx = kx.hypot(1.);
    let sy = ky.hypot(1.);
    let c = (bevel - (2. - 2_f64.sqrt()) * u).max(0.);
    let w_bot = w0 - 2. * sx * u;
    let d_bot = d0 - 2. * sy * u;
    let w_top = w_bot - 2. * kx * h;
    let d_top = d_bot - 2. * ky * h;
    let vol = w_bot * d_bot * h - (w_bot * ky + d_bot * kx) * h * h
        + (4. / 3.) * kx * ky * h * h * h
        - (c * c / 2.) * h;
    let bot = w_bot * d_bot - c * c / 2.;
    let top = w_top * d_top - c * c / 2.;
    let lat = (d_bot + d_top) * h * sx + (w_bot + w_top) * h * sy - (2. - 2_f64.sqrt()) * c * h;
    (vol, bot, top, lat)
}

fn hand_draft_rib_vanish(k: f64, t: f64) -> (f64, f64) {
    // Stock 80x60 h=40 draft k + Rib 20x12x12 on top, bottom open.
    let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
    let v_out = v0 + 20. * 12. * 12.;
    let a_out = b0 + t0 + l0 + 2. * (20. + 12.) * 12.;
    let (v1, b1, t1, l1) = frustum_va(80., 60., k, k, 40. - t, t, 0.);
    let (v_rib, a_rib) = if t < 6. {
        let (rw, rd) = (20. - 2. * t, 12. - 2. * t);
        (rw * rd * 12., 2. * (rw + rd) * 12.)
    } else {
        (0., 0.)
    };
    let v_in = v1 + v_rib;
    let a_in = b1 + t1 + l1 + a_rib;
    (v_out - v_in, a_out + a_in - 2. * b1)
}

fn hand_two_steps(k: f64, s2w: f64, s2d: f64, s2h: f64, t: f64) -> (f64, f64) {
    // Stock 80x60 h=40 draft k + Rib 20x12x12 + Boss2 s2w x s2d x s2h, bottom open.
    let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
    let v_out = v0 + 20. * 12. * 12. + s2w * s2d * s2h;
    let a_out = b0 + t0 + l0 + 2. * (20. + 12.) * 12. + 2. * (s2w + s2d) * s2h;
    let (v1, b1, t1, l1) = frustum_va(80., 60., k, k, 40. - t, t, 0.);
    let (vr, ar) = if t < 6. {
        (
            (20. - 2. * t) * (12. - 2. * t) * 12.,
            2. * (32. - 4. * t) * 12.,
        )
    } else {
        (0., 0.)
    };
    let (vb, ab) = if 2. * t < s2w.min(s2d) {
        (
            (s2w - 2. * t) * (s2d - 2. * t) * s2h,
            2. * (s2w + s2d - 4. * t) * s2h,
        )
    } else {
        (0., 0.)
    };
    (
        v_out - (v1 + vr + vb),
        a_out + (b1 + t1 + l1 + ar + ab) - 2. * b1,
    )
}

fn hand_two_pockets_neck(k: f64, t: f64) -> (f64, f64) {
    // Stock 80x60 h=40 draft k
    // Pocket 1: x in [-28,-16] (12), y in [-14,-2] (12), depth 12
    // Pocket 2: x in [-28,-16] (12), y in [2,14] (12), depth 12 (4 mm neck y in [-2,2])
    // Boss: x in [4,24] (20), y in [-6,6] (12), h=12
    let (v0, b0, t0, l0) = frustum_va(80., 60., k, k, 40., 0., 0.);
    let v_out = v0 - 2. * (12. * 12. * 12.) + 20. * 12. * 12.;
    let a_out = b0 + t0 + l0 + 2. * (2. * (12. + 12.) * 12.) + 2. * (20. + 12.) * 12.;
    let (v1, b1, t1, l1) = frustum_va(80., 60., k, k, 40. - t, t, 0.);
    let (vp, ap) = if t < 2. {
        let pw = 12. + 2. * t;
        (2. * (pw * pw * 12.), 2. * (4. * pw * 12.))
    } else {
        // Pockets merge into one 12+2t by 28+2t by 12 blockout!
        let pw = 12. + 2. * t;
        let pd = 28. + 2. * t;
        (pw * pd * 12., 2. * (pw + pd) * 12.)
    };
    let (vb, ab) = (
        (20. - 2. * t) * (12. - 2. * t) * 12.,
        2. * (32. - 4. * t) * 12.,
    );
    (
        v_out - (v1 - vp + vb),
        a_out + (b1 + t1 + l1 + ap + ab) - 2. * b1,
    )
}

fn hand_bevel_step(bevel: f64, step_w: f64, step_d: f64, is_pocket: bool, t: f64) -> (f64, f64) {
    let (v0, b0, t0, l0) = frustum_va(80., 60., 0., 0., 40., 0., bevel);
    let sign = if is_pocket { -1. } else { 1. };
    let v_out = v0 + sign * step_w * step_d * 12.;
    let a_out = b0 + t0 + l0 + 2. * (step_w + step_d) * 12.;
    let (v1, b1, t1, l1) = frustum_va(80., 60., 0., 0., 40. - t, t, bevel);
    let (sw, sd) = (step_w - sign * 2. * t, step_d - sign * 2. * t);
    let v_in = v1 + sign * sw * sd * 12.;
    let a_in = b1 + t1 + l1 + 2. * (sw + sd) * 12.;
    (v_out - v_in, a_out + a_in - 2. * b1)
}

// Helpers above and F6 arithmetic from the reviewer's supplied probe_src.rs.
// Independent of meshes. Subtract the aperture twice (outer disk and inner disk).
fn flush(u: f64, k: f64, depth: f64) -> (f64, f64) {
    if depth <= 2. * u {
        return (0., 0.);
    }
    let s = k.hypot(1.);
    let d = u * (1. + k - s);
    let z = d / k;
    let l = depth - 2. * u;
    (d * z * l / 2., d * z + (s - 1.) * z * l - d * l)
}
fn replay(name: &str, t: f64) -> (f64, f64) {
    let k = 0.03;
    let rt = 2_f64.sqrt();
    match &name[..2] {
        "f1" => return hand_two_steps(k, 12., 12., 12., t),
        "f3" => return hand_two_steps(k, 4., 8., 8., t),
        "f4" => return hand_draft_rib_vanish(if name.contains("inward") { k } else { -k }, t),
        "f5" => return hand_two_pockets_neck(k, t),
        "f7" => {
            return if name.contains("pocket") {
                hand_bevel_step(1., 24., 16., true, t)
            } else {
                hand_bevel_step(1., 20., 12., false, t)
            }
        }
        _ => {}
    }
    let skin = |u: f64| {
        if name.contains("pyramid") {
            let p = 60. - 2. * u;
            let h = 10. - u;
            let b = 40. - 2. * u * (rt - 1.);
            return (
                p * p * h + b * b * b / 6.,
                2. * p * p + 4. * p * h + b * b * (rt - 1.),
                p * p,
            );
        }
        if name.starts_with("f6") {
            let (v, b, a, l) = frustum_va(80., 60., 0., 0., 40. - u, u, 0.);
            let c = (1. - (2. - rt) * u).max(0.);
            let (w, d) = (24. - 2. * u, 16. - 2. * u);
            return (
                v + w * d * 12. - c * c * d / 2.,
                b + a + l + 24. * (w + d) - (2. - rt) * c * d - c * c,
                b,
            );
        }
        let (v, b, a, l) = frustum_va(80., 60., k, k, 40. - u, u, 0.);
        if name.starts_with("f2") {
            let w = 16. - 2. * u;
            (
                v + w * w * (24. + u),
                b + a + l + 4. * w * (24. + u),
                b + w * w,
            )
        } else {
            assert!(name.contains("flush"));
            let w = 20. - 2. * u;
            let (dv, da) = flush(u, k, 20.);
            (v + w * w * 12. + dv, b + a + l + 48. * w + da, b)
        }
    };
    let (v, a, _) = skin(0.);
    let (vi, ai, m) = skin(t);
    (v - vi, a + ai - 2. * m)
}

#[derive(Copy, Clone)]
struct Step(&'static str, f64, f64, f64, f64, f64); // command, x, y, width, depth, height
fn layouts(k: f64) -> Vec<(&'static str, Vec<Step>, bool, Vec<f64>)> {
    let rib = Step("rib", 0., 0., 16., 8., 12.);
    let mut rows = vec![
        ("one", vec![rib], false, vec![4.]),
        (
            "touch",
            vec![
                Step("boss", -6., 0., 12., 8., 12.),
                Step("boss", 6., 0., 12., 8., 12.),
            ],
            false,
            vec![4.],
        ),
        (
            "equal_open",
            vec![rib, Step("boss", 12., 20., 12., 8., 12.)],
            true,
            vec![4.],
        ),
        (
            "neck",
            vec![
                rib,
                Step("cut", -30., -8., 12., 12., 10.),
                Step("cut", -30., 8., 12., 12., 10.),
            ],
            false,
            vec![2., 4.],
        ),
        (
            "four",
            vec![
                rib,
                Step("boss", 10., -22., 4., 8., 8.),
                Step("boss", 26., 22., 12., 6., 14.),
                Step("cut", -30., 10., 14., 14., 9.),
            ],
            false,
            vec![2., 3., 4.],
        ),
    ];
    if k > 0. {
        rows.push((
            "flush",
            vec![Step("boss", 70. - 40. * k, 0., 20., 8., 12.)],
            false,
            vec![4.],
        ));
    }
    rows
}
fn make(
    stock: &str,
    k: f64,
    ky: f64,
    kind: &str,
    steps: &[Step],
    open: bool,
    t: f64,
) -> (Document, (f64, f64)) {
    let mut d = Document::new();
    let mut b = match stock {
        "loft" => {
            let a = rect_sketch(&mut d, 0., [0., 0.], [160., 140.]);
            let z = rect_sketch(&mut d, 40., [0., 0.], [144., 126.]);
            d.loft(&[a, z]).unwrap()
        }
        "wedge" => {
            let sk = poly_sketch(
                &mut d,
                Plane::Xz,
                [0., -70., 0.],
                &[[-80., 0.], [80., 0.], [70., -40.], [-70., -40.]],
            );
            d.extrude(sk, 140.).unwrap()
        }
        _ => add_draft_rect(&mut d, [160., 140.], 40., k),
    };
    for &Step(cmd, x, y, w, l, h) in steps {
        b = if cmd == "rib" {
            add_rib_xz(&mut d, b, 40., x - w / 2., x + w / 2., h, l)
        } else {
            add_boss_or_pocket(&mut d, b, 40., [x, y], [w, l], h, cmd == "cut")
        };
    }
    let mut picks = vec![FacePick {
        point: [0., 0., 0.],
        normal: [0., 0., -1.],
    }];
    if open {
        picks.push(FacePick {
            point: [0., 0., 52.],
            normal: [0., 0., 1.],
        });
    }
    d.shell_faces(b, t, picks).unwrap();
    let skin = |u: f64| {
        let (mut v, bot, top, lat) = frustum_va(160., 140., k, ky, 40. - u, u, 0.);
        let (mut a, mut mouth) = (bot + top + lat, bot);
        for (i, &Step(cmd, _, _, mut w, mut l, mut h)) in steps.iter().enumerate() {
            if kind == "touch" {
                if i == 1 {
                    continue;
                }
                w = 24.;
            }
            if kind == "neck" && u >= 2. && i > 0 {
                if i == 2 {
                    continue;
                }
                l = 28.;
            }
            let sign = if cmd == "cut" { -1. } else { 1. };
            w -= 2. * u * sign;
            l -= 2. * u * sign;
            if w <= 0. || l <= 0. {
                continue;
            }
            if i == 0 && open {
                h += u;
                mouth += w * l;
            }
            v += sign * w * l * h;
            a += 2. * (w + l) * h;
            if kind == "flush" {
                let (dv, da) = flush(u, k, 8.);
                v += dv;
                a += da;
            }
        }
        (v, a, mouth)
    };
    let (v, a, _) = skin(0.);
    let (vi, ai, m) = skin(t);
    (d, (v - vi, a + ai - 2. * m))
}

#[test]
fn matrix() {
    let dir = std::path::PathBuf::from(std::env::var("P").unwrap())
        .join("notes-mitrefall/review-dk-ribdraft1-evidence");
    let mut docs = vec![];
    let mut paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|r| r.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "unchecked"))
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 22);
    for p in paths {
        let d = Document::from_json(&fs::read_to_string(&p).unwrap()).unwrap();
        let name = p
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .trim_end_matches(".solid.unchecked")
            .to_owned();
        let Kind::Shell { thickness: t, .. } = d.items().last().unwrap().kind else {
            panic!()
        };
        docs.push((
            name,
            t,
            d,
            replay(p.file_name().unwrap().to_str().unwrap(), t),
            false,
        ));
    }
    let mut stocks = vec![];
    for angle in [2_f64, 5., 15., 30., -2., -5., -15., -30.] {
        let k = angle.to_radians().tan();
        stocks.push((format!("draft{angle}"), k, k));
    }
    stocks.extend([("loft".into(), 0.2, 0.175), ("wedge".into(), 0.25, 0.)]);
    for (stock, k, ky) in stocks {
        for (kind, steps, open, events) in layouts(k) {
            let mut walls = vec![0.05];
            for u in events {
                walls.extend([u - 0.05, u, u + 0.05]);
            }
            for t in walls {
                let (d, h) = make(&stock, k, ky, kind, &steps, open, t);
                docs.push((format!("{stock}_{kind}_{t}"), t, d, h, open && t >= 4.));
            }
        }
    }
    for (name, t, _, (v, a), covered) in &docs {
        eprintln!("PLAN\t{name}\t{t}\t{v}\t{a}\t{covered}");
    }
    for (name, _, d, _, _) in docs {
        let s = d.tagged_solid_of(d.items().last().unwrap().id).unwrap();
        for mut eng in [
            MeshEngine::new(),
            MeshEngine::for_command(),
            MeshEngine::mesh_only(),
        ] {
            eprintln!("CASE\t{name}");
            let _ = eng.build_within(&s, Duration::from_secs(120));
        }
    }
}
#[test]
fn tracked_shells() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for line in std::fs::read_to_string(
        std::path::Path::new(&std::env::var("P").unwrap()).join("m-tracked.tsv"),
    )
    .unwrap()
    .lines()
    .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[2] == "[]" {
            continue;
        }
        let d = solid_model::Document::open(&root.join(f[0])).unwrap();
        for id in f[2].trim_matches(['[', ']']).split(',') {
            let id = id.trim().parse().unwrap();
            if let Some(s) = d.tagged_solid_of(id) {
                for (j, mut e) in [
                    solid_engine::MeshEngine::new(),
                    solid_engine::MeshEngine::mesh_only(),
                ]
                .into_iter()
                .enumerate()
                {
                    let result = e.build_within(&s, std::time::Duration::from_secs(120));
                    let word = match result {
                        Ok(m) => format!("{}\t{}\t{}", m.exact, m.volume, m.area),
                        Err(err) => format!("err\t-\t{}", err.message),
                    };
                    eprintln!("TRACK\t{}\t{id}\t{j}\t{word}", f[0]);
                }
            } else {
                eprintln!("TRACK\t{}\t{id}\t-\tmissing\t-\t-", f[0]);
            }
        }
    }
}
