//! Review DT independent probe suite (untracked, removed before finish).
//! Runs items 2, 3, 4, 5, 8, 11, 12 against MeshEngine::build_within (120 s CPU).
use solid_engine::{
    placement_matrix, shown_step, BoolMode, FacePick, MeshEngine, Outline, Plane, Plane3,
    Profile, ProfileSection, Segment, SketchFrame, Solid, P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, Kind, PatternKind, Shape, ShapeKind};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

const OUT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dt";
const TIMEOUT: Duration = Duration::from_secs(120);

fn tag() -> String {
    std::env::var("REVIEW_DT_TAG").unwrap_or_else(|_| "trial".into())
}

fn out_path(name: &str) -> PathBuf {
    PathBuf::from(OUT_DIR).join(format!("{name}_{}.tsv", tag()))
}

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}
extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
}
fn thread_cpu_secs() -> f64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    // macOS CLOCK_THREAD_CPUTIME_ID = 16
    let rc = unsafe { clock_gettime(16, &mut ts) };
    assert_eq!(rc, 0, "clock_gettime(CLOCK_THREAD_CPUTIME_ID) failed");
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

struct EvalRow {
    route: &'static str,
    raw_v: Option<f64>,
    raw_a: Option<f64>,
    shown_v: Option<f64>,
    shown_a: Option<f64>,
    step_v: Option<f64>,
    step_a: Option<f64>,
    refusal: String,
    cpu_s: f64,
}

fn eval_one(entry: &str, recipe: &Solid) -> EvalRow {
    let mut engine = match entry {
        "new" => MeshEngine::new(),
        "cmd" => MeshEngine::for_command(),
        "mesh" => MeshEngine::mesh_only(),
        _ => panic!("unknown entry {entry}"),
    };
    let t0 = thread_cpu_secs();
    let res = engine.build_within(recipe, TIMEOUT);
    let cpu_s = thread_cpu_secs() - t0;
    match res {
        Ok(m) => {
            let rv = m.shown_volume(0.);
            let ra = m.shown_area(0.);
            let sv = shown_step(rv.error);
            let sa = shown_step(ra.error);
            let wv = rv.readable(None).map(|v| format!("{v:.3}").parse::<f64>().unwrap());
            let wa = ra.readable(None).map(|a| format!("{a:.3}").parse::<f64>().unwrap());
            EvalRow {
                route: if m.exact { "exact" } else { "tri" },
                raw_v: Some(m.volume),
                raw_a: Some(m.area),
                shown_v: wv,
                shown_a: wa,
                step_v: Some(sv),
                step_a: Some(sa),
                refusal: "-".into(),
                cpu_s,
            }
        }
        Err(e) => EvalRow {
            route: "refused",
            raw_v: None,
            raw_a: None,
            shown_v: None,
            shown_a: None,
            step_v: None,
            step_a: None,
            refusal: e.message.replace('\t', " ").replace('\n', " "),
            cpu_s,
        },
    }
}

fn fmt_opt(v: Option<f64>) -> String {
    match v {
        Some(x) => format!("{x:.6}"),
        None => "-".into(),
    }
}

fn fmt_shown(v: Option<f64>) -> String {
    match v {
        Some(x) => format!("{x:.3}"),
        None => "-".into(),
    }
}

// =========================================================================
// Independent Document helpers (reading NO file of shell_mitres)
// =========================================================================
fn mk_rect(d: &mut Document, z: f64, center: [f64; 2], size: [f64; 2]) -> ItemId {
    let sk = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.sketch_centre_rectangle(sk, center, size, None, false, &[]).unwrap();
    sk
}

fn mk_poly(d: &mut Document, plane: Plane, pos: [f64; 3], pts: &[[f64; 2]]) -> ItemId {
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

fn mk_draft(d: &mut Document, base: [f64; 2], h: f64, k: f64) -> ItemId {
    let sk = mk_rect(d, 0., [0., 0.], base);
    let b = d.extrude(sk, h).unwrap();
    if k != 0. {
        d.set_extrude_draft(b, k.atan().to_degrees()).unwrap();
    }
    b
}

fn mk_rib(d: &mut Document, base: ItemId, z: f64, x0: f64, x1: f64, h: f64, thick: f64) -> ItemId {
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
        &Kind::Rib { source: base, sketch: sk, thickness: thick, flipped: false },
    )
    .unwrap()
}

fn mk_step(d: &mut Document, base: ItemId, z: f64, c: [f64; 2], sz: [f64; 2], h: f64, cut: bool) -> ItemId {
    let sk = mk_rect(d, z, c, sz);
    let tool = d.extrude(sk, if cut { -h } else { h }).unwrap();
    d.combine(if cut { CombineMode::Cut } else { CombineMode::Union }, &[base, tool]).unwrap()
}

fn mk_pyramid_doc(d: &mut Document) -> ItemId {
    let sk = mk_rect(d, 0., [0., 0.], [40., 40.]);
    let mut body = d.extrude(sk, 20.).unwrap();
    for (plane, pos) in [(Plane::Xz, [0., -25., 0.]), (Plane::Yz, [-25., 0., 0.])] {
        for sign in [1., -1.] {
            let mut pts = [
                [sign * 20., 0.],
                [sign * 25., 0.],
                [sign * 25., -25.],
                [0., -25.],
                [0., -20.],
            ];
            if plane == Plane::Yz {
                for p in &mut pts {
                    p.swap(0, 1);
                }
            }
            if sign < 0. {
                pts.reverse();
            }
            let sk = mk_poly(d, plane, pos, &pts);
            let tool = d.extrude(sk, 50.).unwrap();
            body = d.combine(CombineMode::Cut, &[body, tool]).unwrap();
        }
    }
    let sk = mk_rect(d, -10., [0., 0.], [60., 60.]);
    let plinth = d.extrude(sk, 10.).unwrap();
    d.combine(CombineMode::Union, &[plinth, body]).unwrap()
}

fn build_item2_recipe(name: &str) -> (Document, ItemId, Solid) {
    let mut d = Document::new();
    let k_deg = |deg: f64| deg.to_radians().tan();
    let (body, bottom, open_top_pick): (ItemId, f64, Option<FacePick>) = match name {
        "f1_1" | "f1_2" => {
            let mut b = mk_draft(&mut d, [80., 60.], 40., 0.03);
            b = mk_rib(&mut d, b, 40., -10., 10., 12., 12.);
            b = mk_step(&mut d, b, 40., [14., -18.], [12., 12.], 12., false);
            (b, 0., None)
        }
        "f2_0.5" | "f2_2" => {
            let mut b = mk_draft(&mut d, [80., 60.], 40., 0.03);
            b = mk_step(&mut d, b, 40., [-15., 0.], [16., 16.], 12., false);
            b = mk_step(&mut d, b, 40., [15., 0.], [16., 16.], 12., false);
            (b, 0., Some(FacePick { point: [-15., 0., 52.], normal: [0., 0., 1.] }))
        }
        "f3_2.5" => {
            let mut b = mk_draft(&mut d, [80., 60.], 40., 0.03);
            b = mk_rib(&mut d, b, 40., -10., 10., 12., 12.);
            b = mk_step(&mut d, b, 40., [-28., -18.], [4., 8.], 8., false);
            (b, 0., None)
        }
        "f4_in_6" => {
            let mut b = mk_draft(&mut d, [80., 60.], 40., 0.03);
            b = mk_rib(&mut d, b, 40., -10., 10., 12., 12.);
            (b, 0., None)
        }
        "f5_2.5" => {
            let mut b = mk_draft(&mut d, [80., 60.], 40., 0.03);
            b = mk_step(&mut d, b, 40., [-22., -8.], [12., 12.], 12., true);
            b = mk_step(&mut d, b, 40., [-22., 8.], [12., 12.], 12., true);
            b = mk_step(&mut d, b, 40., [14., 0.], [20., 12.], 12., false);
            (b, 0., None)
        }
        "f6_2" => {
            let b = d.add(ShapeKind::Box);
            d.set_shape(b, Shape::Box { width: 80., height: 60., depth: 40. });
            d.set_position(b, [0.; 3]);
            let b = mk_step(&mut d, b, 20., [0., 0.], [24., 16.], 12., false);
            let b = d.chamfer(b, 1., vec![[12., 0., 32.]]).unwrap();
            (b, -20., None)
        }
        "f8_pyramid_1" => (mk_pyramid_doc(&mut d), -10., None),
        "f8_flush_1" => {
            let mut b = mk_draft(&mut d, [80., 60.], 40., 0.03);
            b = mk_step(&mut d, b, 40., [28.8, 0.], [20., 20.], 12., false);
            (b, 0., None)
        }
        _ => {
            // Generated names: <stock>_<layout>_<wall>
            let parts: Vec<&str> = name.split('_').collect();
            let stock_str = parts[0];
            let layout = if parts.len() == 4 && parts[1] == "equal" { "equal_open" } else { parts[1] };
            let (mut b, kx): (ItemId, f64) = if let Some(deg_s) = stock_str.strip_prefix("draft") {
                let deg: f64 = deg_s.parse().unwrap();
                let k = k_deg(deg);
                (mk_draft(&mut d, [160., 140.], 40., k), k)
            } else if stock_str == "loft" {
                let a = mk_rect(&mut d, 0., [0., 0.], [160., 140.]);
                let c = mk_rect(&mut d, 40., [0., 0.], [144., 126.]);
                (d.loft(&[a, c]).unwrap(), 0.2)
            } else if stock_str == "wedge" {
                let sk = mk_poly(&mut d, Plane::Xz, [0., -70., 0.], &[[-80., 0.], [80., 0.], [70., -40.], [-70., -40.]]);
                (d.extrude(sk, 140.).unwrap(), 0.25)
            } else {
                panic!("unknown stock {stock_str}");
            };
            let mut top_open = None;
            match layout {
                "one" => {
                    b = mk_rib(&mut d, b, 40., -8., 8., 12., 8.);
                }
                "touch" => {
                    b = mk_step(&mut d, b, 40., [-6., 0.], [12., 8.], 12., false);
                    b = mk_step(&mut d, b, 40., [6., 0.], [12., 8.], 12., false);
                }
                "equal_open" => {
                    b = mk_rib(&mut d, b, 40., -8., 8., 12., 8.);
                    b = mk_step(&mut d, b, 40., [12., 20.], [12., 8.], 12., false);
                    top_open = Some(FacePick { point: [0., 0., 52.], normal: [0., 0., 1.] });
                }
                "neck" => {
                    b = mk_rib(&mut d, b, 40., -8., 8., 12., 8.);
                    b = mk_step(&mut d, b, 40., [-30., -8.], [12., 12.], 10., true);
                    b = mk_step(&mut d, b, 40., [-30., 8.], [12., 12.], 10., true);
                }
                "four" => {
                    b = mk_rib(&mut d, b, 40., -8., 8., 12., 8.);
                    b = mk_step(&mut d, b, 40., [10., -22.], [4., 8.], 8., false);
                    b = mk_step(&mut d, b, 40., [26., 22.], [12., 6.], 14., false);
                    b = mk_step(&mut d, b, 40., [-30., 10.], [14., 14.], 9., true);
                }
                "island" => {
                    b = mk_step(&mut d, b, 40., [0., 0.], [80., 54.], 16., true);
                    b = mk_step(&mut d, b, 24., [0., 0.], [16., 8.], 9., false);
                }
                "flush" => {
                    b = mk_step(&mut d, b, 40., [70. - 40. * kx, 0.], [20., 8.], 12., false);
                }
                _ => panic!("unknown layout {layout}"),
            }
            (b, 0., top_open)
        }
    };
    let wall: f64 = name.rsplit('_').next().unwrap().parse().unwrap();
    let mut picks = vec![FacePick { point: [0., 0., bottom], normal: [0., 0., -1.] }];
    if let Some(p) = open_top_pick {
        picks.push(p);
    }
    let sh = d.shell_faces(body, wall, picks).unwrap();
    let solid = d.tagged_solid_of(sh).unwrap();
    (d, sh, solid)
}

#[test]
fn probe_item2() {
    let rows = [
        ("f1_1", "new"),
        ("f1_2", "mesh"),
        ("f2_0.5", "cmd"),
        ("f2_2", "new"),
        ("f3_2.5", "new"),
        ("f4_in_6", "cmd"),
        ("f5_2.5", "mesh"),
        ("f6_2", "cmd"),
        ("f8_pyramid_1", "new"),
        ("draft2_one_3.95", "new"),
        ("draft5_touch_0.05", "cmd"),
        ("draft15_equal_open_3.95", "cmd"),
        ("draft5_neck_2.05", "mesh"),
        ("draft15_four_2.95", "mesh"),
        ("draft30_island_4.05", "new"),
        ("draft30_flush_3.95", "mesh"),
        ("draft-2_one_3.95", "cmd"),
        ("draft-5_touch_4.05", "mesh"),
        ("draft-15_equal_open_3.95", "new"),
        ("draft-15_four_1.95", "new"),
        ("draft-15_island_4", "cmd"),
        ("draft-30_neck_3.95", "mesh"),
        ("draft-30_one_0.05", "cmd"),
        ("loft_one_3.95", "new"),
        ("loft_one_3.95", "mesh"),
        ("loft_neck_2.05", "cmd"),
        ("loft_island_4", "mesh"),
        ("wedge_one_4.05", "new"),
        ("wedge_touch_4", "cmd"),
        ("wedge_four_2.95", "mesh"),
    ];
    let mut f = File::create(out_path("item2")).unwrap();
    writeln!(f, "case\tentry\troute\trawV\trawA\tshownV\tshownA\tstepV\tstepA\trefusal\tcpu_s").unwrap();
    for (name, entry) in rows {
        let (_, _, recipe) = build_item2_recipe(name);
        let r = eval_one(entry, &recipe);
        writeln!(
            f,
            "{name}\t{entry}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}",
            r.route,
            fmt_opt(r.raw_v),
            fmt_opt(r.raw_a),
            fmt_shown(r.shown_v),
            fmt_shown(r.shown_a),
            fmt_opt(r.step_v),
            fmt_opt(r.step_a),
            r.refusal,
            r.cpu_s
        )
        .unwrap();
    }
}

// =========================================================================
// Item 3: Rule 1, on stocks of our own (and transforms)
// =========================================================================
fn mk_rule1_stock(pocket_x: [f64; 2]) -> Solid {
    let base = Solid::DraftedExtrude {
        profile: Profile {
            outlines: vec![Outline::Rect { center: [0., 0.], size: [160., 140.] }],
        },
        plane: Plane::Xy,
        height: 40.,
        both: false,
        draft: 5.,
    };
    let rect_prism = |x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64| Solid::Placed {
        solid: Box::new(Solid::Extrude {
            profile: Profile {
                outlines: vec![Outline::Rect {
                    center: [(x0 + x1) * 0.5, (y0 + y1) * 0.5],
                    size: [x1 - x0, y1 - y0],
                }],
            },
            plane: Plane::Xy,
            height: z1 - z0,
            both: false,
        }),
        position: [0., 0., z0],
        rotation: [0.; 3],
    };
    // Boss 1: [-40, 20] x [-30, 30] x [40, 48] (main patch of F at z=48)
    // Boss 3: [-60, -40] x [-30, 30] x [40, 56] (creates re-entrant edge of F at x=-40)
    // Boss C: [-16, 4] x [-10, 10] x [48, 58] (creates interior hole in F)
    // Boss 2: [32, 52] x [-20, 20] x [40, 48] (second separate patch of F at z=48)
    let united = Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(base),
        tools: vec![
            rect_prism(-40., 20., -30., 30., 40., 48.),
            rect_prism(-60., -40., -30., 30., 40., 56.),
            rect_prism(-16., 4., -10., 10., 48., 58.),
            rect_prism(32., 52., -20., 20., 40., 48.),
        ],
    };
    // Blind vertical pocket cut from bottom (z=-1 to z=46) so ceiling is z=46 (normal -Z, moves UP to 46+t)
    let pocket = rect_prism(pocket_x[0], pocket_x[1], -4., 4., -1., 46.);
    Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(united),
        tools: vec![pocket],
    }
}

fn transform_pick(p: FacePick, pos: P3, rot: P3) -> FacePick {
    let m = placement_matrix(pos, rot);
    let pt = [
        m[0][0] * p.point[0] + m[0][1] * p.point[1] + m[0][2] * p.point[2] + m[0][3],
        m[1][0] * p.point[0] + m[1][1] * p.point[1] + m[1][2] * p.point[2] + m[1][3],
        m[2][0] * p.point[0] + m[2][1] * p.point[1] + m[2][2] * p.point[2] + m[2][3],
    ];
    let n = [
        m[0][0] * p.normal[0] + m[0][1] * p.normal[1] + m[0][2] * p.normal[2],
        m[1][0] * p.normal[0] + m[1][1] * p.normal[1] + m[1][2] * p.normal[2],
        m[2][0] * p.normal[0] + m[2][1] * p.normal[1] + m[2][2] * p.normal[2],
    ];
    FacePick { point: pt, normal: n }
}

fn rule1_hand_volume(pocket_w: f64, t: f64) -> f64 {
    let k = 5.0_f64.to_radians().tan();
    let s = k.hypot(1.);
    let frust = |u: f64| {
        let w0 = 160. - 2. * s * u;
        let d0 = 140. - 2. * s * u;
        let h = 40. - u;
        let w1 = w0 - 2. * k * h;
        let d1 = d0 - 2. * k * h;
        let wm = 0.5 * (w0 + w1);
        let dm = 0.5 * (d0 + d1);
        (h / 6.) * (w0 * d0 + 4. * wm * dm + w1 * d1)
    };
    let skin = |u: f64| {
        // Frustum + lower combined boss1+3 (80x60x8) + upper boss3 (20x60x8) + bossC (20x20x10) + boss2 (20x40x8) - pocket (pw x 8 x 46)
        frust(u)
            + (80. - 2. * u) * (60. - 2. * u) * 8.
            + (20. - 2. * u) * (60. - 2. * u) * 8.
            + (20. - 2. * u) * (20. - 2. * u) * 10.
            + (20. - 2. * u) * (40. - 2. * u) * 8.
            - (pocket_w + 2. * u) * (8. + 2. * u) * (46. + u)
    };
    skin(0.) - skin(t)
}

#[test]
fn probe_item3() {
    let base_pick = FacePick { point: [60., 0., 0.], normal: [0., 0., -1.] };
    let t = 1.2;
    let cases = [
        ("outside_boss3", [-54., -46.], true, rule1_hand_volume(8., t)),
        ("outside_in_hole", [-10., -2.], true, rule1_hand_volume(8., t)),
        ("inside_face", [-32., -24.], false, rule1_hand_volume(8., t)),
        ("on_edge", [-48., -42.], false, rule1_hand_volume(6., t)),
        ("on_hole_rim", [-14., -2.], false, rule1_hand_volume(12., t)),
        ("on_second_patch", [38., 46.], false, rule1_hand_volume(8., t)),
    ];
    let mut f = File::create(out_path("item3")).unwrap();
    writeln!(f, "case\ttransform\tentry\texpect_build\thandV\troute\trawV\tshownV\tstepV\trefusal").unwrap();
    for (name, px, expect_build, hv) in cases {
        let stock = mk_rule1_stock(px);
        let recipe = Solid::Shell { solid: Box::new(stock), thickness: t, open: vec![base_pick] };
        for entry in ["mesh", "new", "cmd"] {
            let r = eval_one(entry, &recipe);
            writeln!(
                f,
                "{name}\tbase\t{entry}\t{expect_build}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
            )
            .unwrap();
        }
    }
    // Now test rotations, mirrors, and translations on BOTH an outside (build) and inside/rim (decline) stock
    let tf_cases = [
        ("outside_boss3", [-54., -46.], true, rule1_hand_volume(8., t)),
        ("outside_in_hole", [-10., -2.], true, rule1_hand_volume(8., t)),
        ("on_hole_rim", [-14., -2.], false, rule1_hand_volume(12., t)),
        ("on_second_patch", [38., 46.], false, rule1_hand_volume(8., t)),
    ];
    let rotations: [(&str, P3); 9] = [
        ("rot_x30", [30., 0., 0.]),
        ("rot_x45", [45., 0., 0.]),
        ("rot_x90", [90., 0., 0.]),
        ("rot_y30", [0., 30., 0.]),
        ("rot_y45", [0., 45., 0.]),
        ("rot_y90", [0., 90., 0.]),
        ("rot_z30", [0., 0., 30.]),
        ("rot_z45", [0., 0., 45.]),
        ("rot_z90", [0., 0., 90.]),
    ];
    let translations: [(&str, P3); 3] = [
        ("move_1m", [1e3, 0., 0.]),
        ("move_1km", [1e6, 0., 0.]),
        ("move_100km", [1e8, 0., 0.]),
    ];
    for (name, px, expect_build, hv) in tf_cases {
        for (tname, rot) in rotations {
            let stock = Solid::Placed {
                solid: Box::new(mk_rule1_stock(px)),
                position: [0.; 3],
                rotation: rot,
            };
            let pick = transform_pick(base_pick, [0.; 3], rot);
            let recipe = Solid::Shell { solid: Box::new(stock), thickness: t, open: vec![pick] };
            let r = eval_one("mesh", &recipe);
            writeln!(
                f,
                "{name}\t{tname}\tmesh\t{expect_build}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
            )
            .unwrap();
        }
        for (mname, plane, sign) in [
            ("mirror_yz", Plane3::Yz, [-1., 1., 1.]),
            ("mirror_xz", Plane3::Xz, [1., -1., 1.]),
            ("mirror_xy", Plane3::Xy, [1., 1., -1.]),
        ] {
            let stock = Solid::Mirror {
                solid: Box::new(mk_rule1_stock(px)),
                plane,
                offset: 0.,
                keep: false,
            };
            let pick = FacePick {
                point: [base_pick.point[0] * sign[0], base_pick.point[1] * sign[1], base_pick.point[2] * sign[2]],
                normal: [base_pick.normal[0] * sign[0], base_pick.normal[1] * sign[1], base_pick.normal[2] * sign[2]],
            };
            let recipe = Solid::Shell { solid: Box::new(stock), thickness: t, open: vec![pick] };
            let r = eval_one("mesh", &recipe);
            writeln!(
                f,
                "{name}\t{mname}\tmesh\t{expect_build}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
            )
            .unwrap();
        }
        for (tname, pos) in translations {
            let stock = Solid::Placed {
                solid: Box::new(mk_rule1_stock(px)),
                position: pos,
                rotation: [0.; 3],
            };
            let pick = transform_pick(base_pick, pos, [0.; 3]);
            let recipe = Solid::Shell { solid: Box::new(stock), thickness: t, open: vec![pick] };
            let r = eval_one("mesh", &recipe);
            writeln!(
                f,
                "{name}\t{tname}\tmesh\t{expect_build}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
            )
            .unwrap();
        }
    }
}

// =========================================================================
// Item 4: Rule 2, on the parts a person makes
// =========================================================================
fn mk_extrude_poly(d: &mut Document, pts: &[[f64; 2]], h: f64) -> ItemId {
    let sk = mk_poly(d, Plane::Xy, [0.; 3], pts);
    d.extrude(sk, h).unwrap()
}

fn build_item4_parts() -> Vec<(String, Solid, f64)> {
    let s2 = 2.0_f64.sqrt();
    let loss = 2. - s2;
    let mut out: Vec<(String, Solid, f64)> = vec![];

    // Helper for top-edge chamfer volume loss on straight edge of length L, chamfer leg c, inset u:
    // At inset u, leg shrinks to cu = max(0, c - (2-sqrt(2))*u).
    // NOTE: if two adjacent top edges meet at a 90-deg corner, subtract corner overlap!
    // We place our 2 chamfers on NON-ADJACENT top edges so their volume losses are strictly additive and exact!

    // 1. L with 1 Chamfer and 2 Chamfers
    // L: [0,0]->[60,0]->[60,16]->[16,16]->[16,60]->[0,60], height 30, open bottom z=0
    // Area = 60*16 + 44*16 = 1664. At inset u (u < 8): (60-2u)*(16-2u) + (44)*(16-2u) = (104-2u)*(16-2u).
    // At u >= 8: arm fills completely -> inner cavity = 0! Wait: at u=8.5, whole L fills (width 16)!
    // So make one leg wider (24) and one narrow (16):
    // [0,0]->[60,0]->[60,24]->[16,24]->[16,60]->[0,60], h=30:
    // For u < 8: inner L has arms (24-2u) and (16-2u): area = (60-2u)*(24-2u) + (36)*(16-2u)
    // For 8 <= u < 12: narrow vertical arm (16) fills completely! Remaining horizontal rectangle [u, 60-u] x [u, 24-u], area = (60-2u)*(24-2u)!
    let l_pts = [[0., 0.], [60., 0.], [60., 24.], [16., 24.], [16., 60.], [0., 60.]];
    let l_hand = |u: f64, chamfers: &[(f64, f64)]| -> f64 {
        // chamfers: list of (edge_len_at_u_fn_base, c), placed on [60, 0..24] (len 24-2u) and [0..16, 60] (len 16-2u)
        let skin = |x: f64| {
            let h = 30. - x;
            let mut v = if x < 8. {
                ((60. - 2. * x) * (24. - 2. * x) + 36. * (16. - 2. * x)) * h
            } else {
                (60. - 2. * x).max(0.) * (24. - 2. * x).max(0.) * h
            };
            for &(base_l, c) in chamfers {
                let len = (base_l - 2. * x).max(0.);
                let cu = (c - loss * x).max(0.);
                v -= 0.5 * cu * cu * len;
            }
            v
        };
        skin(0.) - skin(u)
    };
    for (label, edges, ch_spec) in [
        ("L_1chamfer", vec![[60., 12., 30.]], vec![(24., 2.)]),
        ("L_2chamfers", vec![[60., 12., 30.], [8., 60., 30.]], vec![(24., 2.), (16., 2.)]),
    ] {
        for wall in [1.5, 4.0, 8.5] {
            let mut d = Document::new();
            let b = mk_extrude_poly(&mut d, &l_pts, 30.);
            let b = d.chamfer(b, 2., edges.clone()).unwrap();
            let sh = d.shell_faces(b, wall, vec![FacePick { point: [30., 12., 0.], normal: [0., 0., -1.] }]).unwrap();
            out.push((format!("{label}_w{wall}"), d.tagged_solid_of(sh).unwrap(), l_hand(wall, &ch_spec)));
        }
    }

    // 2. T with 1 Chamfer and 2 Chamfers
    // Flange [-40, 40] x [16, 40] (80x24), Stem [-8, 8] x [-24, 16] (16x40), h=30, open bottom z=0
    // Non-adjacent top edges: [-40, 28, 30] (len 24) and [40, 28, 30] (len 24)
    let t_pts = [
        [-40., 16.], [-8., 16.], [-8., -24.], [8., -24.], [8., 16.],
        [40., 16.], [40., 40.], [-40., 40.],
    ];
    let t_hand = |u: f64, nch: usize| -> f64 {
        let skin = |x: f64| {
            let h = 30. - x;
            let mut v = if x < 8. {
                ((80. - 2. * x) * (24. - 2. * x) + 40. * (16. - 2. * x)) * h
            } else {
                (80. - 2. * x).max(0.) * (24. - 2. * x).max(0.) * h
            };
            let cu = (2. - loss * x).max(0.);
            v -= (nch as f64) * 0.5 * cu * cu * (24. - 2. * x).max(0.);
            v
        };
        skin(0.) - skin(u)
    };
    for (label, edges, nch) in [
        ("T_1chamfer", vec![[40., 28., 30.]], 1),
        ("T_2chamfers", vec![[40., 28., 30.], [-40., 28., 30.]], 2),
    ] {
        for wall in [1.5, 4.0, 8.5] {
            let mut d = Document::new();
            let b = mk_extrude_poly(&mut d, &t_pts, 30.);
            let b = d.chamfer(b, 2., edges.clone()).unwrap();
            let sh = d.shell_faces(b, wall, vec![FacePick { point: [0., 28., 0.], normal: [0., 0., -1.] }]).unwrap();
            out.push((format!("{label}_w{wall}"), d.tagged_solid_of(sh).unwrap(), t_hand(wall, nch)));
        }
    }

    // 3. U with 1 Chamfer and 2 Chamfers
    // Base [-40, 40] x [-30, -6] (80x24), Left arm [-40, -24] x [-6, 30] (16x36), Right arm [24, 40] x [-6, 30] (16x36), h=30
    // Non-adjacent top edges: [-32, 30, 30] (len 16) and [32, 30, 30] (len 16)
    // Wait: at wall=8.5, both arms fill completely (width 16) and base (width 24) stays hollow!
    let u_pts = [
        [-40., -30.], [40., -30.], [40., 30.], [24., 30.],
        [24., -6.], [-24., -6.], [-24., 30.], [-40., 30.],
    ];
    let u_hand = |u: f64, nch: usize| -> f64 {
        let skin = |x: f64| {
            let h = 30. - x;
            let mut v = if x < 8. {
                ((80. - 2. * x) * (24. - 2. * x) + 2. * 36. * (16. - 2. * x)) * h
            } else {
                (80. - 2. * x).max(0.) * (24. - 2. * x).max(0.) * h
            };
            let cu = (2. - loss * x).max(0.);
            v -= (nch as f64) * 0.5 * cu * cu * (16. - 2. * x).max(0.);
            v
        };
        skin(0.) - skin(u)
    };
    for (label, edges, nch) in [
        ("U_1chamfer", vec![[32., 30., 30.]], 1),
        ("U_2chamfers", vec![[32., 30., 30.], [-32., 30., 30.]], 2),
    ] {
        for wall in [1.5, 4.0, 8.5] {
            let mut d = Document::new();
            let b = mk_extrude_poly(&mut d, &u_pts, 30.);
            let b = d.chamfer(b, 2., edges.clone()).unwrap();
            let sh = d.shell_faces(b, wall, vec![FacePick { point: [0., -18., 0.], normal: [0., 0., -1.] }]).unwrap();
            out.push((format!("{label}_w{wall}"), d.tagged_solid_of(sh).unwrap(), u_hand(wall, nch)));
        }
    }

    // 4. Stepped block with a Draft on one face (+X face slopes from x=50 at z=0 to x=40 at z=30, k=1/3)
    // Extruded trapezoid in XZ across Y [-30, 30], plus boss [-26, -10] x [-4, 4] x [30, 42] (16x8x12, fills at w=4)
    let step_draft_hand = |u: f64| -> f64 {
        let k = 1.0_f64 / 3.0;
        let s = k.hypot(1.);
        let skin = |x: f64| {
            let h = 30. - x;
            let yw = 60. - 2. * x;
            // x_left = -50 + x; x_right(z) = 50 - x*s - k*z
            let w0 = (50. - x * s) - (-50. + x);
            let w1 = w0 - k * h;
            let base_v = 0.5 * (w0 + w1) * h * yw;
            let boss_v = (16. - 2. * x).max(0.) * (8. - 2. * x).max(0.) * 12.;
            base_v + boss_v
        };
        skin(0.) - skin(u)
    };
    for wall in [1.5, 4.5] {
        let mut d = Document::new();
        let sk = mk_poly(&mut d, Plane::Xz, [0., -30., 0.], &[[-50., 0.], [50., 0.], [40., -30.], [-50., -30.]]);
        let b = d.extrude(sk, 60.).unwrap();
        let b = mk_step(&mut d, b, 30., [-18., 0.], [16., 8.], 12., false);
        let sh = d.shell_faces(b, wall, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
        out.push((format!("stepped_one_draft_w{wall}"), d.tagged_solid_of(sh).unwrap(), step_draft_hand(wall)));
    }

    // 5. Plate with a pocket and a sloping rib
    // Plate 120 x 80 x 16 ([-60, 60] x [-40, 40] x [0, 16]), pocket [-45, -15] x [-15, 15] x [8, 16] (30x30x8),
    // sloping rib on top z=16: right-triangular prism in XZ: (10, 16) -> (10, 28) -> (46, 16) (base 36, height 12, thickness 8 along Y [-4, 4])
    // Note: slope of rib top is k = 12/36 = 1/3, slant factor s = sqrt(10)/3.
    let plate_rib_hand = |u: f64| -> f64 {
        let k = 12.0_f64 / 36.0;
        let s = k.hypot(1.);
        let skin = |x: f64| {
            // Plate [-60,60]x[-40,40]x[0,16]
            let plate_v = (120. - 2. * x) * (80. - 2. * x) * (16. - x);
            // Pocket 30x30x8
            let pocket_v = (30. + 2. * x) * (30. + 2. * x) * 8.;
            // Sloping rib (x in [10, 46], z in [16, 16 + (46-x)*k], y in [-4, 4]):
            // At inset x: y in [-4+x, 4-x] (width 8-2x); x >= 10+x; z <= 16 + (46 - X)*k - x*s; z >= 16 - x
            // Above z = 16 - x: at X = 10 + x, height above (16-x) is (36 - x)*k - x*s + x = 12 - x*(k + s - 1)
            // Base length along X above z = 16 - x: h_tri / k
            let rib_w = (8. - 2. * x).max(0.);
            let h_tri = (12. - x * (k + s - 1.)).max(0.);
            let b_tri = h_tri / k;
            let rib_v = 0.5 * b_tri * h_tri * rib_w;
            plate_v - pocket_v + rib_v
        };
        skin(0.) - skin(u)
    };
    for wall in [1.5, 4.5] {
        let mut d = Document::new();
        let sk = mk_rect(&mut d, 0., [0., 0.], [120., 80.]);
        let b = d.extrude(sk, 16.).unwrap();
        let b = mk_step(&mut d, b, 16., [-30., 0.], [30., 30.], 8., true);
        // Sloping rib via Kind::Rib on XZ plane (u = x, v = -z)
        let rsk = d.add_sketch(Plane::Xz);
        d.sketch_add_path(
            rsk,
            [10., -16.],
            &[
                Segment::Line { to: [10., -28.] },
                Segment::Line { to: [46., -16.] },
            ],
            &[],
        )
        .unwrap();
        let b = d
            .commit_built_section(
                d.revision(),
                &Kind::Rib { source: b, sketch: rsk, thickness: 8., flipped: false },
            )
            .unwrap();
        let sh = d.shell_faces(b, wall, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
        out.push((format!("plate_pocket_sloping_rib_w{wall}"), d.tagged_solid_of(sh).unwrap(), plate_rib_hand(wall)));
    }

    // 6. Loft with a boss: similar Loft 100x80 at z=0 to 80x64 at z=30 (kx=1/3, ky=4/15), boss 16x8x12 at z=30
    let loft_boss_hand = |u: f64| -> f64 {
        let kx = 10.0_f64 / 30.0;
        let ky = 8.0_f64 / 30.0;
        let sx = kx.hypot(1.);
        let sy = ky.hypot(1.);
        let skin = |x: f64| {
            let h = 30. - x;
            let w0 = 100. - 2. * sx * x;
            let d0 = 80. - 2. * sy * x;
            let w1 = w0 - 2. * kx * h;
            let d1 = d0 - 2. * ky * h;
            let v_loft = (h / 6.) * (w0 * d0 + (w0 + w1) * (d0 + d1) + w1 * d1);
            let v_boss = (16. - 2. * x).max(0.) * (8. - 2. * x).max(0.) * 12.;
            v_loft + v_boss
        };
        skin(0.) - skin(u)
    };
    for wall in [1.5, 4.5] {
        let mut d = Document::new();
        let a = mk_rect(&mut d, 0., [0., 0.], [100., 80.]);
        let c = mk_rect(&mut d, 30., [0., 0.], [80., 64.]);
        let b = d.loft(&[a, c]).unwrap();
        let b = mk_step(&mut d, b, 30., [0., 0.], [16., 8.], 12., false);
        let sh = d.shell_faces(b, wall, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
        out.push((format!("loft_boss_w{wall}"), d.tagged_solid_of(sh).unwrap(), loft_boss_hand(wall)));
    }

    // 7. Mirror of stepped block with draft on one face (symmetric double-drafted block with 2 mirrored bosses!)
    // Half: x in [0, 50] at z=0 to [0, 40] at z=30, y in [-30, 30], boss at [18, 0] size 16x8x12, mirrored across YZ (x=0, keep=true)
    let mirror_hand = |u: f64| -> f64 {
        let k = 1.0_f64 / 3.0;
        let s = k.hypot(1.);
        let skin = |x: f64| {
            let h = 30. - x;
            let yw = 60. - 2. * x;
            let w0 = 100. - 2. * s * x;
            let w1 = w0 - 2. * k * h;
            let base_v = 0.5 * (w0 + w1) * h * yw;
            let bosses_v = 2. * (16. - 2. * x).max(0.) * (8. - 2. * x).max(0.) * 12.;
            base_v + bosses_v
        };
        skin(0.) - skin(u)
    };
    for wall in [1.5, 4.5] {
        let mut d = Document::new();
        let sk = mk_poly(&mut d, Plane::Xz, [0., -30., 0.], &[[0., 0.], [50., 0.], [40., -30.], [0., -30.]]);
        let b = d.extrude(sk, 60.).unwrap();
        let b = mk_step(&mut d, b, 30., [18., 0.], [16., 8.], 12., false);
        let b = d.mirror_with_mode(b, Plane3::Yz, 0., true, true).unwrap();
        let sh = d.shell_faces(b, wall, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
        out.push((format!("mirror_draft_boss_w{wall}"), d.tagged_solid_of(sh).unwrap(), mirror_hand(wall)));
    }

    // 8. Pattern of bosses on drafted block (160x100x30, 5 deg draft, 3 patterned bosses 12x8x12 spacing 28 along X)
    let pattern_hand = |u: f64| -> f64 {
        let k = 5.0_f64.to_radians().tan();
        let s = k.hypot(1.);
        let skin = |x: f64| {
            let h = 30. - x;
            let w0 = 160. - 2. * s * x;
            let d0 = 100. - 2. * s * x;
            let w1 = w0 - 2. * k * h;
            let d1 = d0 - 2. * k * h;
            let base_v = (h / 6.) * (w0 * d0 + (w0 + w1) * (d0 + d1) + w1 * d1);
            let bosses_v = 3. * (12. - 2. * x).max(0.) * (8. - 2. * x).max(0.) * 12.;
            base_v + bosses_v
        };
        skin(0.) - skin(u)
    };
    for wall in [1.5, 4.5] {
        let mut d = Document::new();
        let base = mk_draft(&mut d, [160., 100.], 30., 5.0_f64.to_radians().tan());
        let bsk = mk_rect(&mut d, 30., [-28., 0.], [12., 8.]);
        let boss = d.extrude(bsk, 12.).unwrap();
        let pat = d
            .pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 28., count: 3 })
            .unwrap();
        let b = d.combine(CombineMode::Union, &[base, pat]).unwrap();
        let sh = d.shell_faces(b, wall, vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }]).unwrap();
        out.push((format!("pattern_draft_bosses_w{wall}"), d.tagged_solid_of(sh).unwrap(), pattern_hand(wall)));
    }

    // 9. 20-degree notch with 0.5 mm walls (shellnotch1: 5812.405 for 5841.854 on main)
    {
        let m = 10.0_f64.to_radians().tan();
        let h_n = 22.0_f64;
        let a_n = h_n * m;
        let pts = [
            [-30., -30.], [30., -30.], [30., 30.],
            [a_n, 30.], [0., 30. - h_n], [-a_n, 30.],
            [-30., 30.],
        ];
        // Section area at inset u: (60-2u)^2 minus inset V-notch
        // V-notch tip moves down by u / sin(10 deg), top moves down by u, so notch depth increases by u*(1/sin(10) - 1)
        let sec_area = |u: f64| {
            let side = 60. - 2. * u;
            let depth = h_n + u * (1. / 10.0_f64.to_radians().sin() - 1.);
            let half_w = depth * m;
            side * side - half_w * depth
        };
        for n_open in [1usize, 2] {
            let mut d = Document::new();
            let ex = mk_extrude_poly(&mut d, &pts, 30.);
            let mut picks = vec![FacePick { point: [0., -20., 30.], normal: [0., 0., 1.] }];
            if n_open == 2 {
                picks.push(FacePick { point: [0., -20., 0.], normal: [0., 0., -1.] });
            }
            let sh = d.shell_faces(ex, 0.5, picks).unwrap();
            let hv = sec_area(0.) * 30. - sec_area(0.5) * (30. - (2 - n_open) as f64 * 0.5);
            out.push((format!("notch20_w0.5_open{n_open}"), d.tagged_solid_of(sh).unwrap(), hv));
        }
    }

    out
}

#[test]
fn probe_item4() {
    let parts = build_item4_parts();
    let mut f = File::create(out_path("item4")).unwrap();
    writeln!(f, "part\tentry\thandV\troute\trawV\tshownV\tstepV\trefusal").unwrap();
    for (name, recipe, hv) in parts {
        for entry in ["new", "cmd", "mesh"] {
            let r = eval_one(entry, &recipe);
            writeln!(
                f,
                "{name}\t{entry}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
            )
            .unwrap();
        }
    }
}

// =========================================================================
// Item 5: Exemptions (20 convex + 20 orthogonal + steep convex loft + boundaries)
// =========================================================================
fn mk_loft_solid(bot: Vec<[f64; 2]>, top: Vec<[f64; 2]>, h: f64) -> Solid {
    let make_sec = |pts: Vec<[f64; 2]>, z: f64| ProfileSection {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: pts[0],
                segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
            }],
        },
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [0., 0., z],
            rotation: [0.; 3],
        },
    };
    Solid::Loft { sections: vec![make_sec(bot, 0.), make_sec(top, h)] }
}

fn reg_poly(n: usize, r: f64) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * (i as f64) / (n as f64);
            [r * a.cos(), r * a.sin()]
        })
        .collect()
}

#[test]
fn probe_item5() {
    let mut f = File::create(out_path("item5")).unwrap();
    writeln!(f, "group\tcase\thandV\troute\trawV\tshownV\tstepV\trefusal").unwrap();

    // A. 20 convex Lofts (not known_planar -> reach mitres::cutter -> convex exemption -> wall_layers!)
    // Regular n-gon frustums (n = 3, 4, 5, 6, 8) x 4 (slope/wall/open) combinations = 20 convex stocks
    let mut idx = 0;
    for (n, r0, r1, h, t) in [
        (4, 50., 40., 30., 2.0),
        (4, 50., 35., 30., 3.0),
        (4, 60., 45., 40., 4.0),
        (4, 40., 50., 30., 2.5), // outward taper
        (3, 50., 38., 30., 2.0),
        (3, 60., 42., 40., 3.0),
        (3, 45., 55., 30., 1.5),
        (3, 55., 40., 35., 4.0),
        (5, 50., 40., 30., 2.0),
        (5, 60., 44., 40., 3.5),
        (5, 45., 55., 30., 2.0),
        (5, 50., 36., 30., 4.0),
        (6, 50., 40., 30., 2.0),
        (6, 60., 42., 40., 3.0),
        (6, 40., 52., 30., 2.5),
        (6, 55., 38., 35., 4.0),
        (8, 50., 40., 30., 2.0),
        (8, 60., 45., 40., 3.0),
        (8, 45., 55., 30., 1.5),
        (8, 55., 40., 35., 2.5),
    ] {
        idx += 1;
        let loft = mk_loft_solid(reg_poly(n, r0), reg_poly(n, r1), h);
        let recipe = Solid::Shell {
            solid: Box::new(loft),
            thickness: t,
            open: vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }],
        };
        // Exact hand volume for regular n-gon frustum with circumradius r0 -> r1, apothem a = r * cos(pi/n):
        let cos_a = (std::f64::consts::PI / (n as f64)).cos();
        let tan_a = (std::f64::consts::PI / (n as f64)).tan();
        let a0 = r0 * cos_a;
        let a1 = r1 * cos_a;
        let k = (a0 - a1) / h; // inward apothem slope
        let s = k.hypot(1.);
        let vol_frust = |u: f64| {
            let hi = h - u;
            let ap0 = a0 - s * u;
            let ap1 = ap0 - k * hi;
            // Area of regular n-gon with apothem ap is n * ap^2 * tan(pi/n)
            let area0 = (n as f64) * ap0 * ap0 * tan_a;
            let area1 = (n as f64) * ap1 * ap1 * tan_a;
            (hi / 3.) * (area0 + area1 + (area0 * area1).sqrt())
        };
        let hv = vol_frust(0.) - vol_frust(t);
        let r = eval_one("mesh", &recipe);
        writeln!(
            f,
            "convex\tconvex_{idx:02}_n{n}_t{t}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
            r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
        )
        .unwrap();
    }

    // Extra convex probe: similar-square convex Loft with ONE vertical side (-X) and ONE steep 63.4-deg sloped side (+X), OPEN AT TOP!
    {
        // Bottom [-50, 90] x [-50, 90] (140x140) at z=0, Top [-50, 10] x [-10, 50] (60x60) at z=40, open TOP z=40, wall t=4
        let bot = vec![[-50., -50.], [90., -50.], [90., 90.], [-50., 90.]];
        let top = vec![[-50., -10.], [10., -10.], [10., 50.], [-50., 50.]];
        let loft = mk_loft_solid(bot, top, 40.);
        let recipe = Solid::Shell {
            solid: Box::new(loft),
            thickness: 4.,
            open: vec![FacePick { point: [-20., 20., 40.], normal: [0., 0., 1.] }],
        };
        let sx = 2.0_f64.hypot(1.);
        let sy = 1.0_f64.hypot(1.);
        let skin = |u: f64| {
            let hi = 40. - u; // z from u to 40
            let w = |z: f64| 140. - 2. * z - u * (1. + sx);
            let d = |z: f64| 140. - 2. * z - 2. * u * sy;
            let z0 = u;
            let zm = 0.5 * (u + 40.);
            let z1 = 40.;
            (hi / 6.) * (w(z0) * d(z0) + 4. * w(zm) * d(zm) + w(z1) * d(z1))
        };
        let hv = skin(0.) - skin(4.);
        for entry in ["mesh", "new"] {
            let r = eval_one(entry, &recipe);
            writeln!(
                f,
                "convex_steep_open_top\tsteep_loft_{entry}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
            )
            .unwrap();
        }
    }

    // B. 20 orthogonal stocks (straight Loft + narrow boss/pocket that fills -> cutter declines -> orthogonal exemption -> wall_layers!)
    for i in 0..20usize {
        let w = 100. + (i as f64) * 4.;
        let d_len = 80. + ((i % 5) as f64) * 5.;
        let h = 30. + ((i % 4) as f64) * 5.;
        let bw = 8.; // fills at t >= 4
        let bl = 16. + ((i % 3) as f64) * 4.;
        let bh = 10. + ((i % 2) as f64) * 4.;
        let t = 4.2 + ((i % 4) as f64) * 0.3; // always > 4.0 so boss fills and cutter declines!
        let rect = |ww: f64, dd: f64| vec![[-ww / 2., -dd / 2.], [ww / 2., -dd / 2.], [ww / 2., dd / 2.], [-ww / 2., dd / 2.]];
        let base = mk_loft_solid(rect(w, d_len), rect(w, d_len), h);
        let boss = Solid::Placed {
            solid: Box::new(Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [bw, bl] }] },
                plane: Plane::Xy,
                height: bh,
                both: false,
            }),
            position: [0., 0., h],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base), tools: vec![boss] };
        let recipe = Solid::Shell {
            solid: Box::new(stock),
            thickness: t,
            open: vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }],
        };
        // Since t > 4 = bw/2, inner boss vanishes completely!
        let hv = (w * d_len * h + bw * bl * bh) - ((w - 2. * t) * (d_len - 2. * t) * (h - t));
        let r = eval_one("mesh", &recipe);
        writeln!(
            f,
            "orthogonal\tortho_{:02}_t{t:.1}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
            i + 1, r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
        )
        .unwrap();
    }

    // C. Boundary 1: Square stock with ONE face 0.001 deg off (100% planar XZ trapezoid + narrow boss that fills at t=4.2)
    {
        let h = 40.;
        let dx = h * 0.001_f64.to_radians().tan();
        let k = dx / h;
        let s = k.hypot(1.);
        let base = Solid::Placed {
            solid: Box::new(Solid::Extrude {
                profile: Profile {
                    outlines: vec![Outline::Path {
                        start: [-60., 0.],
                        segments: [
                            [60., 0.],
                            [60. - dx, -h],
                            [-60., -h],
                        ]
                        .into_iter()
                        .map(|to| Segment::Line { to })
                        .collect(),
                    }],
                },
                plane: Plane::Xz,
                height: 100.,
                both: false,
            }),
            position: [0., -50., 0.],
            rotation: [0.; 3],
        };
        let boss = Solid::Placed {
            solid: Box::new(Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [8., 16.] }] },
                plane: Plane::Xy,
                height: 12.,
                both: false,
            }),
            position: [0., 0., h],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base), tools: vec![boss] };
        for t in [3.5, 4.2] {
            let recipe = Solid::Shell {
                solid: Box::new(stock.clone()),
                thickness: t,
                open: vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }],
            };
            let skin = |u: f64| {
                let hi = h - u;
                let yw = 100. - 2. * u;
                let w0 = (60. - u * s) - (-60. + u);
                let w1 = w0 - k * hi;
                0.5 * (w0 + w1) * hi * yw + (8. - 2. * u).max(0.) * (16. - 2. * u).max(0.) * 12.
            };
            let hv = skin(0.) - skin(t);
            let r = eval_one("mesh", &recipe);
            writeln!(
                f,
                "boundary_angle\tsquare_off_0.001deg_t{t}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
            )
            .unwrap();
        }
    }

    // D. Boundary 2: Convex stock (similar tapered Loft 100x80 -> 80x64) with a 0.001 mm deep dent (pocket) on top!
    {
        let h = 40.;
        let kx = 10.0_f64 / 40.0; // 100->80
        let ky = 8.0_f64 / 40.0;  // 80->64 (both ratio 0.8 -> 100% planar!)
        let sx = kx.hypot(1.);
        let sy = ky.hypot(1.);
        let bot = vec![[-50., -40.], [50., -40.], [50., 40.], [-50., 40.]];
        let top = vec![[-40., -32.], [40., -32.], [40., 32.], [-40., 32.]];
        let base = mk_loft_solid(bot, top, h);
        // Case D1: single 0.001 mm deep dent centred on top (20x20x0.001) at t=2.0 (cutter builds)
        let dent1 = Solid::Placed {
            solid: Box::new(Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [20., 20.] }] },
                plane: Plane::Xy,
                height: 0.002,
                both: false,
            }),
            position: [0., 0., h - 0.001],
            rotation: [0.; 3],
        };
        let stock1 = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(base.clone()), tools: vec![dent1] };
        let frust = |u: f64| {
            let hi = h - u;
            let w0 = 100. - 2. * sx * u;
            let d0 = 80. - 2. * sy * u;
            let w1 = w0 - 2. * kx * hi;
            let d1 = d0 - 2. * ky * hi;
            (hi / 6.) * (w0 * d0 + (w0 + w1) * (d0 + d1) + w1 * d1)
        };
        let hv1 = (frust(0.) - 20. * 20. * 0.001) - (frust(2.) - 24. * 24. * 0.001);
        let r1 = eval_one("mesh", &Solid::Shell {
            solid: Box::new(stock1),
            thickness: 2.0,
            open: vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }],
        });
        writeln!(
            f,
            "boundary_dent\tconvex_dent_0.001mm_clean_t2\t{hv1:.6}\t{}\t{}\t{}\t{}\t{}",
            r1.route, fmt_opt(r1.raw_v), fmt_shown(r1.shown_v), fmt_opt(r1.step_v), r1.refusal
        )
        .unwrap();

        // Case D2: two 0.001 mm deep dents 2 mm apart ([-11,-1] and [1,11]) at t=2.0 -> bridge closes -> mitres declines!
        let d_a = Solid::Placed {
            solid: Box::new(Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Rect { center: [-6., 0.], size: [10., 10.] }] },
                plane: Plane::Xy,
                height: 0.002,
                both: false,
            }),
            position: [0., 0., h - 0.001],
            rotation: [0.; 3],
        };
        let d_b = Solid::Placed {
            solid: Box::new(Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Rect { center: [6., 0.], size: [10., 10.] }] },
                plane: Plane::Xy,
                height: 0.002,
                both: false,
            }),
            position: [0., 0., h - 0.001],
            rotation: [0.; 3],
        };
        let stock2 = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(base), tools: vec![d_a, d_b] };
        let hv2 = (frust(0.) - 2. * 10. * 10. * 0.001) - (frust(2.) - 26. * 14. * 0.001);
        let r2 = eval_one("mesh", &Solid::Shell {
            solid: Box::new(stock2),
            thickness: 2.0,
            open: vec![FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }],
        });
        writeln!(
            f,
            "boundary_dent\tconvex_dent_0.001mm_decline_t2\t{hv2:.6}\t{}\t{}\t{}\t{}\t{}",
            r2.route, fmt_opt(r2.raw_v), fmt_shown(r2.shown_v), fmt_opt(r2.step_v), r2.refusal
        )
        .unwrap();
    }
}

// =========================================================================
// Item 8: Far out (three stocks of our own at 1e6, 1e8, 1e9 mm)
// =========================================================================
#[test]
fn probe_item8() {
    let mut f = File::create(out_path("item8")).unwrap();
    writeln!(f, "stock\tdist\tentry\troute\trawV\tshownV\tstepV\trefusal").unwrap();
    for dist in [1e6_f64, 1e8, 1e9] {
        // Stock 1: Drafted block 160x140x40 (5 deg) + narrow boss 16x8x12, wall 4.05 (declines cutter, oblique nonconvex)
        let s1 = {
            let base = Solid::DraftedExtrude {
                profile: Profile { outlines: vec![Outline::Rect { center: [dist, 0.], size: [160., 140.] }] },
                plane: Plane::Xy,
                height: 40.,
                both: false,
                draft: 5.,
            };
            let boss = Solid::Placed {
                solid: Box::new(Solid::Extrude {
                    profile: Profile { outlines: vec![Outline::Rect { center: [dist, 0.], size: [16., 8.] }] },
                    plane: Plane::Xy,
                    height: 12.,
                    both: false,
                }),
                position: [0., 0., 40.],
                rotation: [0.; 3],
            };
            let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base), tools: vec![boss] };
            Solid::Shell {
                solid: Box::new(stock),
                thickness: 4.05,
                open: vec![FacePick { point: [dist, 0., 0.], normal: [0., 0., -1.] }],
            }
        };
        // Stock 2: Convex similar tapered Loft 100x80 -> 80x64 h=40 at dist, wall 2.0
        let s2 = {
            let bot = vec![[dist - 50., -40.], [dist + 50., -40.], [dist + 50., 40.], [dist - 50., 40.]];
            let top = vec![[dist - 40., -32.], [dist + 40., -32.], [dist + 40., 32.], [dist - 40., 32.]];
            let loft = mk_loft_solid(bot, top, 40.);
            Solid::Shell {
                solid: Box::new(loft),
                thickness: 2.0,
                open: vec![FacePick { point: [dist, 0., 0.], normal: [0., 0., -1.] }],
            }
        };
        // Stock 3: Orthogonal straight Loft 120x100 h=40 + narrow boss 16x8x12 at dist, wall 4.05
        let s3 = {
            let rect = vec![[dist - 60., -50.], [dist + 60., -50.], [dist + 60., 50.], [dist - 60., 50.]];
            let base = mk_loft_solid(rect.clone(), rect, 40.);
            let boss = Solid::Placed {
                solid: Box::new(Solid::Extrude {
                    profile: Profile { outlines: vec![Outline::Rect { center: [dist, 0.], size: [16., 8.] }] },
                    plane: Plane::Xy,
                    height: 12.,
                    both: false,
                }),
                position: [0., 0., 40.],
                rotation: [0.; 3],
            };
            let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base), tools: vec![boss] };
            Solid::Shell {
                solid: Box::new(stock),
                thickness: 4.05,
                open: vec![FacePick { point: [dist, 0., 0.], normal: [0., 0., -1.] }],
            }
        };
        for (sname, recipe) in [("oblique_nonconvex", s1), ("convex_loft", s2), ("ortho_loft", s3)] {
            for entry in ["mesh", "new"] {
                let r = eval_one(entry, &recipe);
                writeln!(
                    f,
                    "{sname}\t{dist:e}\t{entry}\t{}\t{}\t{}\t{}\t{}",
                    r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
                )
                .unwrap();
            }
        }
    }
}

// =========================================================================
// Item 11: Cost (20 triangle Shells in CPU time)
// =========================================================================
#[test]
fn probe_item11() {
    let cases = [
        "draft2_one_0.05",
        "draft2_one_3.95",
        "draft5_one_3.95",
        "draft15_one_3.95",
        "draft30_one_3.95",
        "draft-2_one_3.95",
        "draft-5_one_3.95",
        "draft-15_one_3.95",
        "draft-30_one_3.95",
        "draft5_touch_3.95",
        "draft15_touch_3.95",
        "draft-5_touch_3.95",
        "draft5_island_3.95",
        "draft15_island_3.95",
        "draft-15_island_3.95",
        "draft5_neck_1.95",
        "draft15_neck_1.95",
        "draft-15_neck_1.95",
        "loft_one_3.95",
        "wedge_one_3.95",
    ];
    let mut f = File::create(out_path("item11")).unwrap();
    writeln!(f, "case\troute\tcpu_s_x5\tmean_cpu_s\trawV").unwrap();
    // Run each case 5 times on fresh mesh_only engines to smooth noise (bounded loop: 5)
    for name in cases {
        let (_, _, recipe) = build_item2_recipe(name);
        let t0 = thread_cpu_secs();
        let mut last_route = "";
        let mut last_v = None;
        for _ in 0..5 {
            let r = eval_one("mesh", &recipe);
            last_route = r.route;
            last_v = r.raw_v;
        }
        let dt = thread_cpu_secs() - t0;
        writeln!(f, "{name}\t{last_route}\t{dt:.6}\t{:.6}\t{}", dt / 5., fmt_opt(last_v)).unwrap();
    }
}

// =========================================================================
// Item 12: Changelog examples (+ save .solid files for Item 6/7 windows)
// =========================================================================
#[test]
fn probe_item12() {
    let examples = [
        ("f1_1", "ex1_f1_1mm"),
        ("f3_2.5", "ex2_f3_2.5mm"),
        ("wedge_one_4.05", "ex3a_wedge_one_4.05"),
        ("wedge_touch_4", "ex3b_wedge_touch_4"),
        ("wedge_touch_4.05", "ex3c_wedge_touch_4.05"),
        ("f8_flush_1", "win_no_thinner_f8_flush"),
    ];
    let mut f = File::create(out_path("item12")).unwrap();
    writeln!(f, "label\tcase\tentry\troute\trawV\trawA\tshownV\tshownA\tstepV\tstepA\trefusal").unwrap();
    for (case, label) in examples {
        let (mut doc, _, recipe) = build_item2_recipe(case);
        // Save .solid files once (when running under tag "main" or "trial")
        let solid_path = PathBuf::from(OUT_DIR).join(format!("{label}_{}.solid", tag()));
        doc.save(&solid_path).unwrap();
        for entry in ["new", "cmd", "mesh"] {
            let r = eval_one(entry, &recipe);
            writeln!(
                f,
                "{label}\t{case}\t{entry}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.route,
                fmt_opt(r.raw_v),
                fmt_opt(r.raw_a),
                fmt_shown(r.shown_v),
                fmt_shown(r.shown_a),
                fmt_opt(r.step_v),
                fmt_opt(r.step_a),
                r.refusal
            )
            .unwrap();
        }
    }
}

#[test]
fn probe_notch_extra() {
    let mut f = File::create(out_path("notch_extra")).unwrap();
    writeln!(f, "case\tentry\thandV\troute\trawV\tshownV\tstepV\trefusal").unwrap();
    for deg in [20usize, 10] {
        let m = (deg as f64 * 0.5).to_radians().tan();
        let h_n = (10. / m).min(22.);
        let a_n = (22. * m).min(10.);
        let pts = [
            [-30., -30.], [30., -30.], [30., 30.],
            [a_n, 30.], [0., 30. - h_n], [-a_n, 30.],
            [-30., 30.],
        ];
        let sec_area = |u: f64| {
            let (w, h) = (60. - 2. * u, 60. - 2. * u);
            let slope = a_n / h_n;
            let top = a_n + u * (slope.hypot(1.) - slope);
            let bot = (top - h * slope).max(0.);
            let run = (top / slope).min(h);
            w * h - (top + bot) * run
        };
        for wall in [0.5, 2.0, 4.0] {
            for (olabel, picks, inner_h) in [
                ("cap1", vec![FacePick { point: [0., -20., 30.], normal: [0., 0., 1.] }], 30. - wall),
                ("cap2", vec![FacePick { point: [0., -20., 30.], normal: [0., 0., 1.] }, FacePick { point: [0., -20., 0.], normal: [0., 0., -1.] }], 30.),
                ("side", vec![FacePick { point: [0., -30., 15.], normal: [0., -1., 0.] }], 30. - 2. * wall),
            ] {
                let mut d = Document::new();
                let ex = mk_extrude_poly(&mut d, &pts, 30.);
                let sh = d.shell_faces(ex, wall, picks).unwrap();
                let recipe = d.tagged_solid_of(sh).unwrap();
                let hv = if olabel == "side" { 0. } else { sec_area(0.) * 30. - sec_area(wall) * inner_h };
                for entry in ["new", "mesh"] {
                    let r = eval_one(entry, &recipe);
                    writeln!(
                        f,
                        "notch{deg}_w{wall}_{olabel}\t{entry}\t{hv:.6}\t{}\t{}\t{}\t{}\t{}",
                        r.route, fmt_opt(r.raw_v), fmt_shown(r.shown_v), fmt_opt(r.step_v), r.refusal
                    )
                    .unwrap();
                }
            }
        }
    }
}
