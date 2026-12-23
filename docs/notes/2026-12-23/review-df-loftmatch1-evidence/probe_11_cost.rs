// Review DF probe for Item 11: 20 Lofts and 20 Shells of Lofts on both trees, in CPU time (CLOCK_PROCESS_CPUTIME_ID).
use solid_engine::{FacePick, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment, SketchFrame, Solid, P2};
use std::io::Write;
use std::time::Duration;

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}
extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
}
fn cpu_secs() -> f64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { clock_gettime(12, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

fn rot(p: P2, deg: f64) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}
fn rect(w: f64, h: f64, deg: f64, off: P2) -> Vec<P2> {
    [[-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2.], [-w / 2., h / 2.]]
        .iter()
        .map(|&p| { let q = rot(p, deg); [q[0] + off[0], q[1] + off[1]] })
        .collect()
}
fn reg_poly(n: usize, r: f64, deg: f64, off: P2) -> Vec<P2> {
    (0..n).map(|k| {
        let a = k as f64 * std::f64::consts::TAU / n as f64 + deg.to_radians();
        [r * a.cos() + off[0], r * a.sin() + off[1]]
    }).collect()
}
fn l_poly(w: f64, h: f64, nw: f64, nh: f64, off: P2) -> Vec<P2> {
    [
        [-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2. - nh],
        [w / 2. - nw, h / 2. - nh], [w / 2. - nw, h / 2.], [-w / 2., h / 2.],
    ].iter().map(|p| [p[0] + off[0], p[1] + off[1]]).collect()
}
fn sec(z: f64, pts: &[P2]) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() }] },
    }
}

#[test]
fn df_item11_cost() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "kind\tname\tcpu_s\tstatus").unwrap();

    // 20 Lofts
    let lofts: Vec<(&str, Vec<(f64, Vec<P2>)>)> = vec![
        ("sq_t20", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 20., [0., 0.]))]),
        ("sq_t44", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 44., [0., 0.]))]),
        ("sq_t45", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 45., [0., 0.]))]),
        ("sq_t44_h1", vec![(0., rect(30., 30., 0., [0., 0.])), (1., rect(30., 30., 44., [0., 0.]))]),
        ("sq_t1e-5", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 1e-5, [0., 0.]))]),
        ("sq_3sec_t", vec![(0., rect(30., 30., 0., [0., 0.])), (12., rect(24., 24., 15., [4., 0.])), (25., rect(18., 18., 30., [8., 0.]))]),
        ("sq_4sec_t", vec![(0., rect(30., 30., 0., [0., 0.])), (8., rect(26., 26., 12., [0., 0.])), (16., rect(22., 22., 24., [0., 0.])), (25., rect(18., 18., 36., [0., 0.]))]),
        ("rect_40x20_20x20", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 20., 0., [0., 0.]))]),
        ("rect_40x20_30x20_l10", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(30., 20., 0., [10., 0.]))]),
        ("rect_3sec_l10", vec![(0., rect(40., 20., 0., [0., 0.])), (12.5, rect(30., 20., 0., [5., 0.])), (25., rect(20., 20., 0., [10., 0.]))]),
        ("rect_4sec_l10", vec![(0., rect(40., 20., 0., [0., 0.])), (8.333, rect(30., 20., 0., [3.333, 0.])), (16.667, rect(20., 20., 0., [6.667, 0.])), (25., rect(20., 30., 0., [10., 0.]))]),
        ("rect_t15", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 20., 15., [0., 0.]))]),
        ("rect_sim_3", vec![(0., rect(16., 8., 0., [0., 0.])), (12.5, rect(23., 11.5, 0., [0., 0.])), (25., rect(30., 15., 0., [0., 0.]))]),
        ("hex_t20", vec![(0., reg_poly(6, 20., 0., [0., 0.])), (25., reg_poly(6, 15., 20., [0., 0.]))]),
        ("hex_3sec_t", vec![(0., reg_poly(6, 20., 0., [0., 0.])), (12., reg_poly(6, 16., 10., [3., 0.])), (25., reg_poly(6, 12., 20., [6., 0.]))]),
        ("pent_t18", vec![(0., reg_poly(5, 18., 0., [0., 0.])), (25., reg_poly(5, 14., 18., [4., -2.]))]),
        ("l2_diff", vec![(0., l_poly(40., 30., 15., 12., [0., 0.])), (25., l_poly(30., 24., 10., 10., [0., 0.]))]),
        ("l2_lean", vec![(0., l_poly(40., 30., 15., 12., [0., 0.])), (25., l_poly(30., 24., 10., 10., [10., 0.]))]),
        ("l3_lean", vec![(0., l_poly(40., 30., 15., 12., [0., 0.])), (12.5, l_poly(34., 26., 12., 10., [5., 0.])), (25., l_poly(28., 22., 10., 8., [10., 0.]))]),
        ("prism_sq", vec![(0., rect(20., 20., 0., [0., 0.])), (25., rect(20., 20., 0., [0., 0.]))]),
    ];
    assert_eq!(lofts.len(), 20);
    for (name, rings) in &lofts {
        let solid = Solid::Loft { sections: rings.iter().map(|(z, p)| sec(*z, p)).collect() };
        let mut engine = MeshEngine::new();
        let t0 = cpu_secs();
        let res = engine.build_within(&solid, Duration::from_secs(120));
        let dt = cpu_secs() - t0;
        let st = match res { Ok(m) => if m.exact { "exact" } else { "about" }, Err(_) => "ERR" };
        writeln!(f, "loft\t{name}\t{dt:.6}\t{st}").unwrap();
    }

    // 20 Shells of Lofts
    let shells: Vec<(&str, Vec<(f64, Vec<P2>)>, f64, P2)> = vec![
        ("sh_r2_str_1.0", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 20., 0., [0., 0.]))], 1.0, [0., 0.]),
        ("sh_r2_l10_1.0", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(30., 20., 0., [10., 0.]))], 1.0, [10., 0.]),
        ("sh_r2_l10_0.1", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(30., 20., 0., [10., 0.]))], 0.1, [10., 0.]),
        ("sh_r3_l10_1.0", vec![(0., rect(40., 20., 0., [0., 0.])), (12.5, rect(30., 20., 0., [5., 0.])), (25., rect(20., 20., 0., [10., 0.]))], 1.0, [10., 0.]),
        ("sh_r4_str_1.7", vec![(0., rect(40., 20., 0., [0., 0.])), (8.333, rect(30., 20., 0., [0., 0.])), (16.667, rect(20., 20., 0., [0., 0.])), (25., rect(20., 30., 0., [0., 0.]))], 1.7, [0., 0.]),
        ("sh_r4_l10_1.9", vec![(0., rect(40., 20., 0., [0., 0.])), (8.333, rect(30., 20., 0., [3.333, 0.])), (16.667, rect(20., 20., 0., [6.667, 0.])), (25., rect(20., 30., 0., [10., 0.]))], 1.9, [10., 0.]),
        ("sh_r3_inout_1.5", vec![(0., rect(24., 12., 0., [0., 0.])), (12.5, rect(30., 16., 0., [5., 0.])), (25., rect(18., 20., 0., [10., 0.]))], 1.5, [10., 0.]),
        ("sh_r3_pinch_1.5", vec![(0., rect(36., 24., 0., [0., 0.])), (12.5, rect(22., 16., 0., [5., 0.])), (25., rect(32., 22., 0., [10., 0.]))], 1.5, [10., 0.]),
        ("sh_l2_str_0.5", vec![(0., l_poly(40., 30., 15., 12., [0., 0.])), (25., l_poly(30., 24., 10., 10., [0., 0.]))], 0.5, [-8., -6.]),
        ("sh_l2_str_1.3", vec![(0., l_poly(40., 30., 15., 12., [0., 0.])), (25., l_poly(30., 24., 10., 10., [0., 0.]))], 1.3, [-8., -6.]),
        ("sh_l2_l10_1.3", vec![(0., l_poly(40., 30., 15., 12., [0., 0.])), (25., l_poly(30., 24., 10., 10., [10., 0.]))], 1.3, [2., -6.]),
        ("sh_l2_x10_0.05", vec![(0., l_poly(400., 300., 150., 120., [0., 0.])), (250., l_poly(300., 240., 100., 100., [0., 0.]))], 0.05, [-80., -60.]),
        ("sh_l3_l10_1.0", vec![(0., l_poly(40., 30., 15., 12., [0., 0.])), (12.5, l_poly(34., 26., 12., 10., [5., 0.])), (25., l_poly(28., 22., 10., 8., [10., 0.]))], 1.0, [3., -6.]),
        ("sh_sq_t1e-6_1.0", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 1e-6, [0., 0.]))], 1.0, [0., 0.]),
        ("sh_sq_t1e-5_1.0", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 20., 1e-5, [0., 0.]))], 1.0, [0., 0.]),
        ("sh_sq_t1e-4_1.0", vec![(0., rect(40., 20., 0., [0., 0.])), (25., rect(20., 20., 1e-4, [0., 0.]))], 1.0, [0., 0.]),
        ("sh_sq_t20_1.0", vec![(0., rect(30., 30., 0., [0., 0.])), (25., rect(30., 30., 20., [0., 0.]))], 1.0, [0., 0.]),
        ("sh_sim_rect3_1.0", vec![(0., rect(16., 8., 0., [0., 0.])), (12.5, rect(23., 11.5, 0., [0., 0.])), (25., rect(30., 15., 0., [0., 0.]))], 1.0, [0., 0.]),
        ("sh_lsim_2_1.0", vec![(0., l_poly(40., 40., 20., 20., [0., 0.])), (25., l_poly(28., 28., 14., 14., [0., 0.]))], 1.0, [-7., -7.]),
        ("sh_prism_1.0", vec![(0., rect(20., 20., 0., [0., 0.])), (25., rect(20., 20., 0., [0., 0.]))], 1.0, [0., 0.]),
    ];
    assert_eq!(shells.len(), 20);
    for (name, rings, t, top_xy) in &shells {
        let z_top = rings.last().unwrap().0;
        let loft = Solid::Loft { sections: rings.iter().map(|(z, p)| sec(*z, p)).collect() };
        let shell = Solid::Shell {
            solid: Box::new(loft),
            thickness: *t,
            open: vec![FacePick { point: [top_xy[0], top_xy[1], z_top], normal: [0., 0., 1.] }],
        };
        let mut engine = MeshEngine::new();
        let t0 = cpu_secs();
        let res = engine.build_within(&shell, Duration::from_secs(120));
        let dt = cpu_secs() - t0;
        let st = match res { Ok(m) => if m.exact { "exact" } else { "about" }, Err(_) => "ERR" };
        writeln!(f, "shell\t{name}\t{dt:.6}\t{st}").unwrap();
    }
}
