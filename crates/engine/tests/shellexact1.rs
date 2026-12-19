//! Tapered straight-sided Lofts promote their planar faces onto exact planes (`shellexact1`,
//! N-446), and the doubt hold never trusts a flat face the kernel keeps as a non-plane.
//!
//! All closed-form hand figures below are written literally into the tables (never computed by
//! the code under test). Because `set_promote_loft_planes` is process-wide, this test binary is
//! its own process and every test holds `PROMOTE_LOCK` through `PromoteGuard`, which restores the
//! switch on drop (panic included).

use makepad_csg_brep_model::ops::{self, new_kernel, set_promote_loft_planes};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::tess::{self, TessOptions};
use makepad_csg_cad::{Shape as CadShape, Sketch};
use solid_engine::*;
use std::f64::consts::PI;
use std::sync::{Mutex, MutexGuard};

static PROMOTE_LOCK: Mutex<()> = Mutex::new(());

struct PromoteGuard<'a> {
    _lock: MutexGuard<'a, ()>,
    previous: bool,
}

impl<'a> PromoteGuard<'a> {
    fn set(on: bool) -> Self {
        let lock = PROMOTE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let previous = set_promote_loft_planes(on);
        Self { _lock: lock, previous }
    }
}

impl Drop for PromoteGuard<'_> {
    fn drop(&mut self) {
        set_promote_loft_planes(self.previous);
    }
}

/// Matches `app/src/fields.rs::show_number`: up to three decimals, no trailing zeros.
fn show_number(v: f64) -> String {
    let mut text = format!("{v:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) {
        text.pop();
    }
    if text == "-0" {
        text = "0".into();
    }
    text
}

fn show_within(v: f64, error: f64) -> String {
    show_number(rounded_within(v, error))
}

fn rect_section(y: f64, w: f64, d: f64) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [0., y, 0.], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [w, d] }] },
    }
}

fn circle_section(y: f64, radius: f64) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [0., y, 0.], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius }] },
    }
}

fn hex_section(y: f64, radius: f64) -> ProfileSection {
    let pts: Vec<[f64; 2]> = (0..6)
        .map(|i| {
            let a = (i as f64) * PI / 3.0;
            [radius * a.cos(), radius * a.sin()]
        })
        .collect();
    let segments: Vec<Segment> = (1..6)
        .map(|i| Segment::Line { to: pts[i] })
        .chain(std::iter::once(Segment::Line { to: pts[0] }))
        .collect();
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [0., y, 0.], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments }] },
    }
}

fn rect_loft_shell(w0: f64, d0: f64, w1: f64, d1: f64, h: f64, thickness: f64, open_top: bool) -> Solid {
    let open = if open_top {
        vec![FacePick { point: [0., h, 0.], normal: [0., 1., 0.] }]
    } else {
        vec![]
    };
    Solid::Shell {
        solid: Box::new(Solid::Loft { sections: vec![rect_section(0., w0, d0), rect_section(h, w1, d1)] }),
        thickness,
        open,
    }
}

struct ShellRow {
    name: &'static str,
    solid: Solid,
    hand_vol: f64,
    hand_area: f64,
    hand_cy: f64,
    shown_vol_on: &'static str,
    shown_area_on: &'static str,
    shown_cy_on: &'static str,
    shown_vol_off: &'static str,
    shown_area_off: &'static str,
}

fn seven_tapered_shells() -> Vec<ShellRow> {
    vec![
        ShellRow {
            name: "flat-1x-t2-open1",
            solid: rect_loft_shell(16., 8., 30., 15., 40., 2., true),
            hand_vol: 5_012.094_691_703_497,
            hand_area: 5_191.430_691_886_836,
            hand_cy: 21.864_359_545_887_286,
            shown_vol_on: "5012.095",
            shown_area_on: "5191.431",
            shown_cy_on: "21.864",
            shown_vol_off: "5012.09",
            shown_area_off: "5191.43",
        },
        ShellRow {
            name: "flat-2x-t4-open1",
            solid: rect_loft_shell(32., 16., 60., 30., 80., 4., true),
            hand_vol: 40_096.757_533_627_98,
            hand_area: 20_765.722_767_547_344,
            hand_cy: 43.728_719_091_774_57,
            shown_vol_on: "40096.758",
            shown_area_on: "20765.723",
            shown_cy_on: "43.729",
            shown_vol_off: "40096.8",
            shown_area_off: "20765.72",
        },
        ShellRow {
            name: "flat-5x-t20-open1",
            solid: rect_loft_shell(80., 40., 150., 75., 200., 20., true),
            hand_vol: 1_065_812.448_909_813_3,
            hand_area: 115_446.328_879_803_94,
            hand_cy: 113.121_418_952_151_15,
            shown_vol_on: "1065812.449",
            shown_area_on: "115446.329",
            shown_cy_on: "113.121",
            shown_vol_off: "1065812",
            shown_area_off: "115446.33",
        },
        ShellRow {
            name: "flat-2x-t1-open1",
            solid: rect_loft_shell(32., 16., 60., 30., 80., 1., true),
            hand_vol: 11_222.378_922_314_718,
            hand_area: 22_625.619_585_117_933,
            hand_cy: 42.528_577_144_232_2,
            shown_vol_on: "11222.379",
            shown_area_on: "22625.62",
            shown_cy_on: "42.529",
            shown_vol_off: "11222.4",
            shown_area_off: "22625.62",
        },
        ShellRow {
            name: "flat-2x-t4-closed",
            solid: rect_loft_shell(32., 16., 60., 30., 80., 4., false),
            hand_vol: 44_522.878_298_534_59,
            hand_area: 22_392.534_199_853_962,
            hand_cy: 47.137_684_474_800_764,
            shown_vol_on: "44522.878",
            shown_area_on: "22392.534",
            shown_cy_on: "47.138",
            shown_vol_off: "44522.9",
            shown_area_off: "22392.53",
        },
        ShellRow {
            name: "flat-steep-t3-open1",
            solid: rect_loft_shell(20., 10., 80., 20., 60., 3., true),
            hand_vol: 21_864.498_756_297_464,
            hand_area: 15_181.952_119_082_77,
            hand_cy: 35.632_631_825_450_986,
            shown_vol_on: "21864.499",
            shown_area_on: "15181.952",
            shown_cy_on: "35.633",
            shown_vol_off: "21864.5",
            shown_area_off: "15181.95",
        },
        ShellRow {
            name: "flat-square-t4-open1",
            solid: rect_loft_shell(32., 32., 60., 60., 80., 4., true),
            hand_vol: 56_915.049_843_471_95,
            hand_area: 29_421.397_192_590_79,
            hand_cy: 42.649_708_769_944_89,
            shown_vol_on: "56915.05",
            shown_area_on: "29421.397",
            shown_cy_on: "42.65",
            shown_vol_off: "56915",
            shown_area_off: "29421.4",
        },
    ]
}

fn two_controls() -> Vec<ShellRow> {
    vec![
        ShellRow {
            name: "flat-const-t4-open1",
            solid: rect_loft_shell(32., 16., 32., 16., 80., 4., true),
            hand_vol: 26_368.0,
            hand_area: 13_568.0,
            hand_cy: 38.893_203_883_495_15,
            shown_vol_on: "26368",
            shown_area_on: "13568",
            shown_cy_on: "38.893",
            shown_vol_off: "26368",
            shown_area_off: "13568",
        },
        ShellRow {
            name: "round-taper-t4-open1",
            solid: Solid::Shell {
                solid: Box::new(Solid::Loft {
                    sections: vec![circle_section(0., 16.), circle_section(80., 30.)],
                }),
                thickness: 4.,
                open: vec![FacePick { point: [0., 80., 0.], normal: [0., 1., 0.] }],
            },
            hand_vol: 44_700.975_616_737_094,
            hand_area: 23_107.511_319_647_65,
            hand_cy: 42.649_708_769_944_894,
            shown_vol_on: "44700.976",
            shown_area_on: "23107.511",
            shown_cy_on: "42.65",
            shown_vol_off: "44700.976",
            shown_area_off: "23107.511",
        },
    ]
}

#[test]
fn table_1_promoted_loft_shells_controls_and_refusals() {
    let _guard = PromoteGuard::set(true);
    let mut failures = Vec::new();

    for row in seven_tapered_shells().into_iter().chain(two_controls()) {
        let mesh = MeshEngine::new().build(&row.solid).unwrap_or_else(|e| panic!("{}: {e}", row.name));
        if !mesh.exact {
            failures.push(format!("{}: expected exact, got {:?}", row.name, mesh.approximation_reason()));
            continue;
        }

        let vol = mesh.shown_volume(0.);
        let area = mesh.shown_area(0.);
        let (centre, c_err) = mesh.shown_centre(0.);

        if shown_step(vol.error) != 1e-3 || shown_step(area.error) != 1e-3 || shown_step(c_err) != 1e-3 {
            failures.push(format!(
                "{}: steps ({}, {}, {}) != 0.001 (errs {:.3e}, {:.3e}, {:.3e}); shown vol={} area={}",
                row.name, shown_step(vol.error), shown_step(area.error), shown_step(c_err),
                vol.error, area.error, c_err, show_number(vol.shown()), show_number(area.shown())
            ));
        }
        if (vol.value - row.hand_vol).abs() > vol.error {
            failures.push(format!(
                "{}: volume {:.9} vs hand {:.9} (off {:+.3e}, bound {:.3e})",
                row.name, vol.value, row.hand_vol, vol.value - row.hand_vol, vol.error
            ));
        }
        if (area.value - row.hand_area).abs() > area.error {
            failures.push(format!(
                "{}: area {:.9} vs hand {:.9} (off {:+.3e}, bound {:.3e})",
                row.name, area.value, row.hand_area, area.value - row.hand_area, area.error
            ));
        }
        if (centre[0]).abs() > c_err || (centre[1] - row.hand_cy).abs() > c_err || (centre[2]).abs() > c_err {
            failures.push(format!(
                "{}: centre {:?} vs hand (0, {:.9}, 0) (bound {:.3e})",
                row.name, centre, row.hand_cy, c_err
            ));
        }
        let v_text = show_number(vol.shown());
        let a_text = show_number(area.shown());
        let c_texts = [
            show_within(centre[0], c_err),
            show_within(centre[1], c_err),
            show_within(centre[2], c_err),
        ];
        if v_text != row.shown_vol_on || a_text != row.shown_area_on || c_texts != ["0", row.shown_cy_on, "0"] {
            failures.push(format!(
                "{}: shown ({v_text}, {a_text}, ({}, {}, {})) != expected ({}, {}, (0, {}, 0))",
                row.name, c_texts[0], c_texts[1], c_texts[2], row.shown_vol_on, row.shown_area_on, row.shown_cy_on
            ));
        }
    }
    assert!(failures.is_empty(), "table 1 failures:\n{}", failures.join("\n"));

    // The four cases the exact route refuses:
    let double = || Solid::Loft { sections: vec![rect_section(0., 32., 16.), rect_section(80., 60., 30.)] };
    let refusals: Vec<(&str, Solid, &str)> = vec![
        (
            "flat-2x-t4-open-bot",
            Solid::Shell {
                solid: Box::new(double()),
                thickness: 4.,
                open: vec![FacePick { point: [0., 0., 0.], normal: [0., -1., 0.] }],
            },
            "the exact kernel could not offset the shell walls inward by 4 mm",
        ),
        (
            "flat-2x-t4-open2",
            Solid::Shell {
                solid: Box::new(double()),
                thickness: 4.,
                open: vec![
                    FacePick { point: [0., 80., 0.], normal: [0., 1., 0.] },
                    FacePick { point: [0., 0., 0.], normal: [0., -1., 0.] },
                ],
            },
            "the exact kernel could not offset the shell walls inward by 4 mm",
        ),
        (
            "flat-3sec-curved-t4",
            Solid::Shell {
                solid: Box::new(Solid::Loft {
                    sections: vec![
                        rect_section(0., 32., 16.),
                        rect_section(40., 50., 25.),
                        rect_section(80., 60., 30.),
                    ],
                }),
                thickness: 4.,
                open: vec![FacePick { point: [0., 80., 0.], normal: [0., 1., 0.] }],
            },
            "an exact loft needs two sections",
        ),
        (
            "flat-hex-t4-open1",
            Solid::Shell {
                solid: Box::new(Solid::Loft { sections: vec![hex_section(0., 16.), hex_section(80., 30.)] }),
                thickness: 4.,
                open: vec![FacePick { point: [0., 80., 0.], normal: [0., 1., 0.] }],
            },
            "an exact loft needs identical outlines here, directly in line",
        ),
    ];
    for (name, solid, expected_reason) in refusals {
        let mesh = MeshEngine::new().build(&solid).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!mesh.exact, "{name}: expected exact-route refusal");
        assert_eq!(mesh.approximation_reason(), Some(expected_reason), "{name}: refusal reason");
    }
}

#[test]
fn table_2_unpromoted_loft_shells_hold_honest_digits() {
    let _guard = PromoteGuard::set(false);
    let mut failures = Vec::new();

    for row in seven_tapered_shells() {
        let mesh = MeshEngine::new().build(&row.solid).unwrap_or_else(|e| panic!("{}: {e}", row.name));
        if !mesh.exact {
            failures.push(format!("{}: expected exact, got {:?}", row.name, mesh.approximation_reason()));
            continue;
        }

        let vol = mesh.shown_volume(0.);
        let area = mesh.shown_area(0.);
        let (centre, c_err) = mesh.shown_centre(0.);

        let v_step = shown_step(vol.error);
        let a_step = shown_step(area.error);
        let c_step = shown_step(c_err);

        if v_step <= 1e-3 {
            failures.push(format!(
                "{}: volume step {v_step} not coarser than 0.001 (err {:.3e}, shown {} vs hand {:.6})",
                row.name, vol.error, show_number(vol.shown()), row.hand_vol
            ));
        }
        if (vol.value - row.hand_vol).abs() > vol.error {
            failures.push(format!(
                "{}: volume {:.9} vs hand {:.9} exceeds bound {:.3e} (off {:+.3e})",
                row.name, vol.value, row.hand_vol, vol.error, vol.value - row.hand_vol
            ));
        }
        if (area.value - row.hand_area).abs() > area.error {
            failures.push(format!(
                "{}: area {:.9} vs hand {:.9} exceeds bound {:.3e} (off {:+.3e})",
                row.name, area.value, row.hand_area, area.error, area.value - row.hand_area
            ));
        }
        if (vol.shown() - row.hand_vol).abs() > v_step {
            failures.push(format!(
                "{}: shown volume {} contradicts hand {:.9} at step {v_step}",
                row.name, vol.shown(), row.hand_vol
            ));
        }
        if (area.shown() - row.hand_area).abs() > a_step {
            failures.push(format!(
                "{}: shown area {} contradicts hand {:.9} at step {a_step}",
                row.name, area.shown(), row.hand_area
            ));
        }
        if (rounded_within(centre[1], c_err) - row.hand_cy).abs() > c_step {
            failures.push(format!(
                "{}: shown centre y {} contradicts hand {:.9} at step {c_step}",
                row.name, rounded_within(centre[1], c_err), row.hand_cy
            ));
        }
        let v_text = show_number(vol.shown());
        let a_text = show_number(area.shown());
        let cy_text = show_within(centre[1], c_err);
        if v_text != row.shown_vol_off || a_text != row.shown_area_off || cy_text != row.shown_cy_on {
            failures.push(format!(
                "{}: shown ({v_text}, {a_text}, cy={cy_text}) != expected ({}, {}, cy={})",
                row.name, row.shown_vol_off, row.shown_area_off, row.shown_cy_on
            ));
        }
    }
    assert!(failures.is_empty(), "table 2 failures:\n{}", failures.join("\n"));
}

#[test]
fn table_3_cut_across_tapered_wall_matches_hand_figures() {
    let double_cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Loft {
            sections: vec![rect_section(0., 32., 16.), rect_section(80., 60., 30.)],
        }),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Box { size: [20., 40., 20.] }),
            position: [0., 40., 15.],
            rotation: [0.; 3],
        }],
    };
    // Closed form for Double (32x16 -> 60x30, H=80) less [x in -10..10, y in 20..60, z in 5..25]:
    // V_loft = 87253 + 1/3, V_cut = 20 * 40 * (3 + 0.0875 * 40) = 5200 -> V = 82053 + 1/3.
    const HAND_VOL: f64 = 82_053.333_333_333_33;
    const HAND_AREA: f64 = 14_212.989_669_017_18;
    const HAND_CY: f64 = 48.258_043_548_911_274;
    const HAND_CZ: f64 = -0.527_807_117_322_067;

    {
        let _guard = PromoteGuard::set(true);
        let mesh = MeshEngine::new().build(&double_cut).unwrap();
        assert!(mesh.exact, "cut across tapered wall: {:?}", mesh.approximation_reason());
        let vol = mesh.shown_volume(0.);
        let area = mesh.shown_area(0.);
        let (centre, c_err) = mesh.shown_centre(0.);
        assert_eq!(shown_step(vol.error), 1e-3);
        assert!((vol.value - HAND_VOL).abs() <= vol.error);
        assert!((area.value - HAND_AREA).abs() <= area.error);
        assert!((centre[0]).abs() <= c_err);
        assert!((centre[1] - HAND_CY).abs() <= c_err);
        assert!((centre[2] - HAND_CZ).abs() <= c_err);
        assert_eq!(show_number(vol.shown()), "82053.333");
        assert_eq!(show_number(area.shown()), "14212.99");
        assert_eq!(show_within(centre[0], c_err), "0");
        assert_eq!(show_within(centre[1], c_err), "48.258");
        assert_eq!(show_within(centre[2], c_err), "-0.528");
    }

    {
        let _guard = PromoteGuard::set(false);
        let mesh = MeshEngine::new().build(&double_cut).unwrap();
        assert!(mesh.exact);
        let vol = mesh.shown_volume(0.);
        assert!(shown_step(vol.error) > 1e-3);
        assert!((vol.value - HAND_VOL).abs() <= vol.error);
        assert!((vol.shown() - HAND_VOL).abs() <= shown_step(vol.error));
        assert_eq!(show_number(vol.shown()), "82053.33");
    }
}

#[test]
fn table_4_wall_triangle_counts_before_and_after_promotion() {
    let double_shell = rect_loft_shell(32., 16., 60., 30., 80., 4., true);
    let double_bare = Solid::Loft {
        sections: vec![rect_section(0., 32., 16.), rect_section(80., 60., 30.)],
    };

    let direct_shell_tris = |promote: bool| -> usize {
        let _guard = PromoteGuard::set(promote);
        let mut k = new_kernel();
        let mk_rect = |w: f64, d: f64| {
            Sketch::new(vec![CadShape::Rect { center: [0., 0.], size: [w, d], corner: 0., chamfer: 0. }])
        };
        let frame = |y: f64| Frame { origin: [0., y, 0.], u: [1., 0., 0.], v: [0., 0., 1.] };
        let loft = ops::loft(&mut k, &[(mk_rect(32., 16.), frame(0.)), (mk_rect(60., 30.), frame(80.))], 1).unwrap();
        let top = makepad_csg_brep_model::query::faces(&k, &mut loft.clone())
            .unwrap()
            .into_iter()
            .find(|f| f.normal.is_some_and(|n| n[1] > 0.99))
            .unwrap()
            .id;
        let mut shelled = ops::shell(&mut k, &loft, 4., &[top]).unwrap();
        let tm = tess::tessellate(&k, &mut shelled, &TessOptions { chord: 0.02, ..Default::default() }).unwrap();
        tm.mesh.triangles.len()
    };

    let (off_disp_shell, off_disp_bare, off_rows) = {
        let _guard = PromoteGuard::set(false);
        let s = MeshEngine::new().build(&double_shell).unwrap().indices.len() / 3;
        let b = MeshEngine::new().build(&double_bare).unwrap().indices.len() / 3;
        let rows: Vec<(&'static str, usize)> = seven_tapered_shells()
            .into_iter()
            .map(|r| (r.name, MeshEngine::new().build(&r.solid).unwrap().indices.len() / 3))
            .collect();
        (s, b, rows)
    };
    let (on_disp_shell, on_disp_bare, on_rows) = {
        let _guard = PromoteGuard::set(true);
        let s = MeshEngine::new().build(&double_shell).unwrap().indices.len() / 3;
        let b = MeshEngine::new().build(&double_bare).unwrap().indices.len() / 3;
        let rows: Vec<(&'static str, usize)> = seven_tapered_shells()
            .into_iter()
            .map(|r| (r.name, MeshEngine::new().build(&r.solid).unwrap().indices.len() / 3))
            .collect();
        (s, b, rows)
    };
    let off_tess002 = direct_shell_tris(false);
    let on_tess002 = direct_shell_tris(true);

    assert_eq!(off_disp_shell, 7264);
    assert_eq!(on_disp_shell, 28);
    assert_eq!(off_tess002, 14112);
    assert_eq!(on_tess002, 28);
    assert_eq!(off_disp_bare, 5236);
    assert_eq!(on_disp_bare, 12);

    for ((name, before), (_, after)) in off_rows.into_iter().zip(on_rows) {
        assert!(before > 3000, "{name}: expected >3000 triangles before promotion, got {before}");
        let expected_after = if name.ends_with("closed") { 24 } else { 28 };
        assert_eq!(after, expected_after, "{name}: triangles after promotion");
    }
}

/// Review CA finding 4 (N-471): an imported Part 21 body whose tapered flat side walls are
/// bilinear B-spline surfaces, drilled with a perpendicular blind Hole on +X (closed circular
/// rim) and with a horizontal through-cylinder along X (closed elliptical rims). `trim_gap`
/// must search both ends of a closed edge so the window writes the full hand digits rather
/// than coarsening to 87190 and 13500.
const BARE_TAPER_STEP: &str = r#"ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('Solid exact bodies'),'2;1');
FILE_NAME('','2026-12-19T06:33:20Z',(''),(''),'Solid','Solid','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));
ENDSEC;
DATA;
#1=CARTESIAN_POINT('',(-23.,40.,0.));
#2=DIRECTION('',(-0.9850304671557042,-0.1723803317522482,0.));
#3=DIRECTION('',(-0.1723803317522482,0.9850304671557042,0.));
#4=AXIS2_PLACEMENT_3D('',#1,#2,#3);
#1000=CARTESIAN_POINT('',(-15.825,-1.0,8.70375));
#1001=CARTESIAN_POINT('',(-15.825,-1.0,-8.70375));
#1002=CARTESIAN_POINT('',(-30.174999999999997,81.0,16.59625));
#1003=CARTESIAN_POINT('',(-30.174999999999997,81.0,-16.59625));
#5=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#1000,#1001),(#1002,#1003)),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);
#6=CARTESIAN_POINT('',(-16.,0.,-8.));
#7=VERTEX_POINT('',#6);
#8=CARTESIAN_POINT('',(-16.,0.,8.));
#9=VERTEX_POINT('',#8);
#10=CARTESIAN_POINT('',(-16.,0.,-8.));
#11=CARTESIAN_POINT('',(-16.,0.,8.));
#12=B_SPLINE_CURVE_WITH_KNOTS('',1,(#10,#11),.UNSPECIFIED.,.U.,.U.,(2,2),(0.,1.),.UNSPECIFIED.);
#13=EDGE_CURVE('',#7,#9,#12,.T.);
#14=ORIENTED_EDGE('',*,*,#13,.F.);
#15=CARTESIAN_POINT('',(-30.,80.,-15.));
#16=VERTEX_POINT('',#15);
#17=CARTESIAN_POINT('',(-16.,0.,-8.));
#18=CARTESIAN_POINT('',(-30.,80.,-15.));
#19=B_SPLINE_CURVE_WITH_KNOTS('',1,(#17,#18),.UNSPECIFIED.,.U.,.U.,(2,2),(0.,1.),.UNSPECIFIED.);
#20=EDGE_CURVE('',#7,#16,#19,.T.);
#21=ORIENTED_EDGE('',*,*,#20,.T.);
#22=CARTESIAN_POINT('',(-30.,80.,15.));
#23=VERTEX_POINT('',#22);
#24=CARTESIAN_POINT('',(-30.,80.,-15.));
#25=CARTESIAN_POINT('',(-30.,80.,15.));
#26=B_SPLINE_CURVE_WITH_KNOTS('',1,(#24,#25),.UNSPECIFIED.,.U.,.U.,(2,2),(0.,1.),.UNSPECIFIED.);
#27=EDGE_CURVE('',#16,#23,#26,.T.);
#28=ORIENTED_EDGE('',*,*,#27,.T.);
#29=CARTESIAN_POINT('',(-16.,0.,8.));
#30=CARTESIAN_POINT('',(-30.,80.,15.));
#31=B_SPLINE_CURVE_WITH_KNOTS('',1,(#29,#30),.UNSPECIFIED.,.U.,.U.,(2,2),(0.,1.),.UNSPECIFIED.);
#32=EDGE_CURVE('',#9,#23,#31,.T.);
#33=ORIENTED_EDGE('',*,*,#32,.F.);
#34=EDGE_LOOP('',(#14,#21,#28,#33));
#35=FACE_OUTER_BOUND('',#34,.F.);
#36=ADVANCED_FACE('',(#35),#5,.T.);
#37=CARTESIAN_POINT('',(0.,40.,11.5));
#38=DIRECTION('',(0.,-0.08716695028090989,0.996193717496113));
#39=DIRECTION('',(0.,0.996193717496113,0.08716695028090989));
#40=AXIS2_PLACEMENT_3D('',#37,#38,#39);
#1004=CARTESIAN_POINT('',(17.4075,-1.0,7.9125));
#1005=CARTESIAN_POINT('',(-17.4075,-1.0,7.9125));
#1006=CARTESIAN_POINT('',(33.1925,81.0,15.087499999999999));
#1007=CARTESIAN_POINT('',(-33.1925,81.0,15.087499999999999));
#41=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#1004,#1005),(#1006,#1007)),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);
#42=CARTESIAN_POINT('',(16.,0.,8.));
#43=VERTEX_POINT('',#42);
#44=CARTESIAN_POINT('',(-16.,0.,8.));
#45=CARTESIAN_POINT('',(16.,0.,8.));
#46=B_SPLINE_CURVE_WITH_KNOTS('',1,(#44,#45),.UNSPECIFIED.,.U.,.U.,(2,2),(1.,2.),.UNSPECIFIED.);
#47=EDGE_CURVE('',#9,#43,#46,.T.);
#48=ORIENTED_EDGE('',*,*,#47,.F.);
#49=ORIENTED_EDGE('',*,*,#32,.T.);
#50=CARTESIAN_POINT('',(30.,80.,15.));
#51=VERTEX_POINT('',#50);
#52=CARTESIAN_POINT('',(-30.,80.,15.));
#53=CARTESIAN_POINT('',(30.,80.,15.));
#54=B_SPLINE_CURVE_WITH_KNOTS('',1,(#52,#53),.UNSPECIFIED.,.U.,.U.,(2,2),(1.,2.),.UNSPECIFIED.);
#55=EDGE_CURVE('',#23,#51,#54,.T.);
#56=ORIENTED_EDGE('',*,*,#55,.T.);
#57=CARTESIAN_POINT('',(16.,0.,8.));
#58=CARTESIAN_POINT('',(30.,80.,15.));
#59=B_SPLINE_CURVE_WITH_KNOTS('',1,(#57,#58),.UNSPECIFIED.,.U.,.U.,(2,2),(0.,1.),.UNSPECIFIED.);
#60=EDGE_CURVE('',#43,#51,#59,.T.);
#61=ORIENTED_EDGE('',*,*,#60,.F.);
#62=EDGE_LOOP('',(#48,#49,#56,#61));
#63=FACE_OUTER_BOUND('',#62,.F.);
#64=ADVANCED_FACE('',(#63),#41,.T.);
#65=CARTESIAN_POINT('',(23.,40.,0.));
#66=DIRECTION('',(0.9850304671557042,-0.1723803317522482,0.));
#67=DIRECTION('',(0.1723803317522482,0.9850304671557042,0.));
#68=AXIS2_PLACEMENT_3D('',#65,#66,#67);
#1008=CARTESIAN_POINT('',(15.825,-1.0,-8.70375));
#1009=CARTESIAN_POINT('',(15.825,-1.0,8.70375));
#1010=CARTESIAN_POINT('',(30.174999999999997,81.0,-16.59625));
#1011=CARTESIAN_POINT('',(30.174999999999997,81.0,16.59625));
#69=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#1008,#1009),(#1010,#1011)),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);
#70=CARTESIAN_POINT('',(16.,0.,-8.));
#71=VERTEX_POINT('',#70);
#72=CARTESIAN_POINT('',(16.,0.,8.));
#73=CARTESIAN_POINT('',(16.,0.,-8.));
#74=B_SPLINE_CURVE_WITH_KNOTS('',1,(#72,#73),.UNSPECIFIED.,.U.,.U.,(2,2),(2.,3.),.UNSPECIFIED.);
#75=EDGE_CURVE('',#43,#71,#74,.T.);
#76=ORIENTED_EDGE('',*,*,#75,.F.);
#77=ORIENTED_EDGE('',*,*,#60,.T.);
#78=CARTESIAN_POINT('',(30.,80.,-15.));
#79=VERTEX_POINT('',#78);
#80=CARTESIAN_POINT('',(30.,80.,15.));
#81=CARTESIAN_POINT('',(30.,80.,-15.));
#82=B_SPLINE_CURVE_WITH_KNOTS('',1,(#80,#81),.UNSPECIFIED.,.U.,.U.,(2,2),(2.,3.),.UNSPECIFIED.);
#83=EDGE_CURVE('',#51,#79,#82,.T.);
#84=ORIENTED_EDGE('',*,*,#83,.T.);
#85=CARTESIAN_POINT('',(16.,0.,-8.));
#86=CARTESIAN_POINT('',(30.,80.,-15.));
#87=B_SPLINE_CURVE_WITH_KNOTS('',1,(#85,#86),.UNSPECIFIED.,.U.,.U.,(2,2),(0.,1.),.UNSPECIFIED.);
#88=EDGE_CURVE('',#71,#79,#87,.T.);
#89=ORIENTED_EDGE('',*,*,#88,.F.);
#90=EDGE_LOOP('',(#76,#77,#84,#89));
#91=FACE_OUTER_BOUND('',#90,.F.);
#92=ADVANCED_FACE('',(#91),#69,.T.);
#93=CARTESIAN_POINT('',(0.,40.,-11.5));
#94=DIRECTION('',(0.,-0.08716695028090989,-0.996193717496113));
#95=DIRECTION('',(0.,0.996193717496113,-0.08716695028090989));
#96=AXIS2_PLACEMENT_3D('',#93,#94,#95);
#1012=CARTESIAN_POINT('',(-17.4075,-1.0,-7.9125));
#1013=CARTESIAN_POINT('',(17.4075,-1.0,-7.9125));
#1014=CARTESIAN_POINT('',(-33.1925,81.0,-15.087499999999999));
#1015=CARTESIAN_POINT('',(33.1925,81.0,-15.087499999999999));
#97=B_SPLINE_SURFACE_WITH_KNOTS('',1,1,((#1012,#1013),(#1014,#1015)),.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.);
#98=CARTESIAN_POINT('',(16.,0.,-8.));
#99=CARTESIAN_POINT('',(-16.,0.,-8.));
#100=B_SPLINE_CURVE_WITH_KNOTS('',1,(#98,#99),.UNSPECIFIED.,.U.,.U.,(2,2),(3.,4.),.UNSPECIFIED.);
#101=EDGE_CURVE('',#71,#7,#100,.T.);
#102=ORIENTED_EDGE('',*,*,#101,.F.);
#103=ORIENTED_EDGE('',*,*,#88,.T.);
#104=CARTESIAN_POINT('',(30.,80.,-15.));
#105=CARTESIAN_POINT('',(-30.,80.,-15.));
#106=B_SPLINE_CURVE_WITH_KNOTS('',1,(#104,#105),.UNSPECIFIED.,.U.,.U.,(2,2),(3.,4.),.UNSPECIFIED.);
#107=EDGE_CURVE('',#79,#16,#106,.T.);
#108=ORIENTED_EDGE('',*,*,#107,.T.);
#109=ORIENTED_EDGE('',*,*,#20,.F.);
#110=EDGE_LOOP('',(#102,#103,#108,#109));
#111=FACE_OUTER_BOUND('',#110,.F.);
#112=ADVANCED_FACE('',(#111),#97,.T.);
#113=CARTESIAN_POINT('',(0.,0.,0.));
#114=DIRECTION('',(0.,-1.,0.));
#115=DIRECTION('',(0.,0.,1.));
#116=AXIS2_PLACEMENT_3D('',#113,#114,#115);
#117=PLANE('',#116);
#118=ORIENTED_EDGE('',*,*,#101,.T.);
#119=ORIENTED_EDGE('',*,*,#13,.T.);
#120=ORIENTED_EDGE('',*,*,#47,.T.);
#121=ORIENTED_EDGE('',*,*,#75,.T.);
#122=EDGE_LOOP('',(#118,#119,#120,#121));
#123=FACE_OUTER_BOUND('',#122,.F.);
#124=ADVANCED_FACE('',(#123),#117,.T.);
#125=CARTESIAN_POINT('',(0.,80.,0.));
#126=DIRECTION('',(0.,1.,0.));
#127=DIRECTION('',(0.,0.,1.));
#128=AXIS2_PLACEMENT_3D('',#125,#126,#127);
#129=PLANE('',#128);
#130=ORIENTED_EDGE('',*,*,#107,.F.);
#131=ORIENTED_EDGE('',*,*,#83,.F.);
#132=ORIENTED_EDGE('',*,*,#55,.F.);
#133=ORIENTED_EDGE('',*,*,#27,.F.);
#134=EDGE_LOOP('',(#130,#131,#132,#133));
#135=FACE_OUTER_BOUND('',#134,.F.);
#136=ADVANCED_FACE('',(#135),#129,.T.);
#137=CLOSED_SHELL('',(#36,#64,#92,#112,#124,#136));
#138=MANIFOLD_SOLID_BREP('bare',#137);
#139=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));
#140=(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.));
#141=(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT());
#142=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(0.00001),#139,'distance_accuracy_value','');
#143=(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#142)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#139,#140,#141)) REPRESENTATION_CONTEXT('','3D'));
#144=APPLICATION_CONTEXT('automotive design');
#145=APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#144);
#146=PRODUCT_CONTEXT('',#144,'mechanical');
#147=PRODUCT('Solid','Solid','',(#146));
#148=PRODUCT_DEFINITION_FORMATION('','',#147);
#149=PRODUCT_DEFINITION_CONTEXT('part definition',#144,'design');
#150=PRODUCT_DEFINITION('design','',#148,#149);
#151=PRODUCT_DEFINITION_SHAPE('','',#150);
#152=CARTESIAN_POINT('',(0.,0.,0.));
#153=DIRECTION('',(0.,0.,1.));
#154=DIRECTION('',(1.,0.,0.));
#155=AXIS2_PLACEMENT_3D('',#152,#153,#154);
#156=ADVANCED_BREP_SHAPE_REPRESENTATION('',(#155,#138),#143);
#157=SHAPE_DEFINITION_REPRESENTATION(#151,#156);
ENDSEC;
END-ISO-10303-21;
"#;

#[test]
fn imported_flat_spline_body_with_hole_holds_hand_digits() {
    let imported = import_step(BARE_TAPER_STEP)
        .expect("import bare-taper STEP")
        .bodies
        .into_iter()
        .next()
        .expect("one imported body")
        .1;
    let base = Solid::Imported(imported);

    // +X blind Hole at (23, 40, 0), diameter 4, depth 5:
    // V_hand = 87253 + 1/3 - 20*pi = 87190.50148026153,
    // A_hand = A_bare + 20*pi = 13498.87818260553.
    const HOLE_HAND_VOL: f64 = 87_190.501_480_261_53;
    const HOLE_HAND_AREA: f64 = 13_498.878_182_605_53;

    let with_hole = Solid::Hole {
        solid: Box::new(base.clone()),
        shape: HoleShape::Straight,
        diameter: 4.,
        depth: Some(5.),
        at: FacePick {
            point: [23., 40., 0.],
            normal: [0.985_030_467_155_704_2, -0.172_380_331_752_248_23, 0.],
        },
    };
    let mesh = MeshEngine::new().build(&with_hole).expect("build imported body with Hole");
    assert!(mesh.exact, "expected exact, got {:?}", mesh.approximation_reason());
    let vol = mesh.shown_volume(0.);
    let area = mesh.shown_area(0.);
    let (_, c_err) = mesh.shown_centre(0.);
    assert_eq!(shown_step(vol.error), 1e-3, "hole volume error {:.3e}", vol.error);
    assert_eq!(shown_step(area.error), 1e-3, "hole area error {:.3e}", area.error);
    assert_eq!(shown_step(c_err), 1e-3, "hole centre error {:.3e}", c_err);
    assert!(
        (vol.value - HOLE_HAND_VOL).abs() <= vol.error,
        "hole volume {:.9} vs hand {:.9} (bound {:.3e})",
        vol.value, HOLE_HAND_VOL, vol.error
    );
    assert!(
        (area.value - HOLE_HAND_AREA).abs() <= area.error,
        "hole area {:.9} vs hand {:.9} (bound {:.3e})",
        area.value, HOLE_HAND_AREA, area.error
    );
    assert_eq!(show_number(vol.shown()), "87190.501");
    assert_eq!(show_number(area.shown()), "13498.878");

    // Slanted through-cylinder along X (closed elliptical rims on both +-X flat spline faces):
    // V_hand = 87253 + 1/3 - 184*pi = 86675.28028507280,
    // A_hand = A_bare + 184*pi - 8*pi*sqrt(1 + 0.175^2) = 13988.58469366343.
    const SLANT_HAND_VOL: f64 = 86_675.280_285_072_8;
    const SLANT_HAND_AREA: f64 = 13_988.584_693_663_43;
    let slanted = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(base),
        tools: vec![Solid::Placed {
            solid: Box::new(Solid::Cylinder { radius: 2., top_radius: 2., height: 100. }),
            position: [0., 40., 0.],
            rotation: [0., 0., 90.],
        }],
    };
    let smesh = MeshEngine::new().build(&slanted).expect("build imported body with slanted bore");
    assert!(smesh.exact, "expected exact, got {:?}", smesh.approximation_reason());
    let svol = smesh.shown_volume(0.);
    let sarea = smesh.shown_area(0.);
    assert_eq!(shown_step(svol.error), 1e-3, "slant volume error {:.3e}", svol.error);
    assert_eq!(shown_step(sarea.error), 1e-3, "slant area error {:.3e}", sarea.error);
    assert!((svol.value - SLANT_HAND_VOL).abs() <= svol.error);
    assert!((sarea.value - SLANT_HAND_AREA).abs() <= sarea.error);
    assert_eq!(show_number(svol.shown()), "86675.28");
    assert_eq!(show_number(sarea.shown()), "13988.585");
}
