use makepad_csg_brep::math::Point2;
use makepad_csg_brep::surface::surface::SurfaceKind;
use makepad_csg_brep::topology::brep::p1 as brep_p1;
use makepad_csg_brep::topology::edge;
use makepad_csg_brep::topology::edgeuse::p1 as eu1;
use makepad_csg_brep_model::ops::{self, new_kernel, Body};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::query::volume_area;
use makepad_csg_brep_model::tess::{self, TessOptions};
use makepad_csg_cad::{Shape as CadShape, Sketch};
use makepad_csg_graph::eval::plane_frame;
use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

fn hex_section(r: f64, y: f64) -> ProfileSection {
    let pts: Vec<[f64; 2]> = (0..6)
        .map(|i| {
            let ang = (i as f64) * PI / 3.0;
            [r * ang.cos(), r * ang.sin()]
        })
        .collect();
    let segs: Vec<Segment> = (1..6)
        .map(|i| Segment::Line { to: pts[i] })
        .chain(std::iter::once(Segment::Line { to: pts[0] }))
        .collect();
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [0.0, y, 0.0], rotation: [0.0; 3] },
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments: segs }] },
    }
}

fn sketch_hex(r: f64) -> Sketch {
    let pts: Vec<[f64; 2]> = (0..6)
        .map(|i| {
            let ang = (i as f64) * PI / 3.0;
            [r * ang.cos(), r * ang.sin()]
        })
        .collect();
    let segs: Vec<makepad_csg_cad::Seg> = (1..6)
        .map(|i| makepad_csg_cad::Seg::Line(pts[i]))
        .chain(std::iter::once(makepad_csg_cad::Seg::Line(pts[0])))
        .collect();
    Sketch::new(vec![CadShape::Path { start: pts[0], segs }])
}

fn analytic_hex_loft_shell(r0: f64, r1: f64, h: f64, t: f64) -> f64 {
    // Regular hexagon of circumradius R has apothem a = R * sqrt(3)/2 and area = 2 * sqrt(3) * a^2.
    let s3 = 3.0_f64.sqrt();
    let a0 = r0 * s3 * 0.5;
    let a1 = r1 * s3 * 0.5;
    let slope = (a1 - a0) / h;
    let sc = (1.0 + slope * slope).sqrt();
    let frustum = |aa: f64, ab: f64, hh: f64| 2.0 * s3 * hh / 3.0 * (aa * aa + aa * ab + ab * ab);
    let v_out = frustum(a0, a1, h);
    let ai_bot = a0 + slope * t - t * sc;
    let ai_top = a1 - t * sc;
    let v_in = frustum(ai_bot, ai_top, h - t);
    v_out - v_in
}

fn rect_section(w: f64, d: f64, y: f64) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [0.0, y, 0.0], rotation: [0.0; 3] },
        profile: Profile { outlines: vec![Outline::Rect { center: [0.0, 0.0], size: [w, d] }] },
    }
}

fn circle_section(r: f64, y: f64) -> ProfileSection {
    ProfileSection {
        frame: SketchFrame { plane: Plane::Xz, position: [0.0, y, 0.0], rotation: [0.0; 3] },
        profile: Profile { outlines: vec![Outline::Circle { center: [0.0, 0.0], radius: r }] },
    }
}

fn sketch_rect(w: f64, d: f64) -> Sketch {
    Sketch::new(vec![CadShape::Rect { center: [0.0, 0.0], size: [w, d], corner: 0.0, chamfer: 0.0 }])
}

fn sketch_circle(r: f64) -> Sketch {
    Sketch::new(vec![CadShape::Circle { center: [0.0, 0.0], r }])
}

/// Exact analytical volume & area of a straight 2-section centered rectangular Loft Shell.
fn analytic_rect_loft_shell(w0: f64, d0: f64, w1: f64, d1: f64, h: f64, t: f64, open_bottom: bool) -> (f64, f64) {
    let (x0, x1) = (w0 * 0.5, w1 * 0.5);
    let (z0, z1) = (d0 * 0.5, d1 * 0.5);
    let a = (x1 - x0) / h;
    let b = (z1 - z0) / h;
    let sa = (1.0 + a * a).sqrt();
    let sb = (1.0 + b * b).sqrt();
    let poly_vol = |xo: f64, zo: f64, y1: f64, y2: f64| {
        4.0 * (xo * zo * (y2 - y1)
            + 0.5 * (xo * b + zo * a) * (y2 * y2 - y1 * y1)
            + (a * b / 3.0) * (y2.powi(3) - y1.powi(3)))
    };
    let v_out = poly_vol(x0, z0, 0.0, h);
    let (xi0, zi0) = (x0 - t * sa, z0 - t * sb);
    let y_bot = if open_bottom { 0.0 } else { t };
    let v_in = poly_vol(xi0, zi0, y_bot, h);

    let area_x = |zo: f64, y1: f64, y2: f64| 2.0 * sa * (zo * (y2 - y1) + 0.5 * b * (y2 * y2 - y1 * y1));
    let area_z = |xo: f64, y1: f64, y2: f64| 2.0 * sb * (xo * (y2 - y1) + 0.5 * a * (y2 * y2 - y1 * y1));
    let a_out_sides = 2.0 * area_x(z0, 0.0, h) + 2.0 * area_z(x0, 0.0, h);
    let a_in_sides = 2.0 * area_x(zi0, y_bot, h) + 2.0 * area_z(xi0, y_bot, h);
    let a_top_rim = 4.0 * x1 * z1 - 4.0 * (xi0 + a * h) * (zi0 + b * h);
    let a_bot = if open_bottom {
        4.0 * x0 * z0 - 4.0 * xi0 * zi0
    } else {
        4.0 * x0 * z0 + 4.0 * (xi0 + a * t) * (zi0 + b * t)
    };
    (v_out - v_in, a_out_sides + a_in_sides + a_top_rim + a_bot)
}

/// Exact analytical volume of a tapered circular frustum Shell (open top, closed bottom).
fn analytic_round_frustum_shell(r0: f64, r1: f64, h: f64, t: f64) -> f64 {
    let slope = (r1 - r0) / h;
    let sc = (1.0 + slope * slope).sqrt();
    let frustum = |ra: f64, rb: f64, hh: f64| PI * hh / 3.0 * (ra * ra + ra * rb + rb * rb);
    let v_out = frustum(r0, r1, h);
    let ri_bot = r0 + slope * t - t * sc;
    let ri_top = r1 - t * sc;
    let v_in = frustum(ri_bot, ri_top, h - t);
    v_out - v_in
}

fn tess_vol_area(tm: &tess::TessMesh) -> (f64, f64) {
    let mut vol = 0.0;
    let mut area = 0.0;
    for tri in &tm.mesh.triangles {
        let a = tm.mesh.vertices[tri[0] as usize];
        let b = tm.mesh.vertices[tri[1] as usize];
        let c = tm.mesh.vertices[tri[2] as usize];
        let ab = [b.x - a.x, b.y - a.y, b.z - a.z];
        let ac = [c.x - a.x, c.y - a.y, c.z - a.z];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        let bc = [
            b.y * c.z - b.z * c.y,
            b.z * c.x - b.x * c.z,
            b.x * c.y - b.y * c.x,
        ];
        vol += (a.x * bc[0] + a.y * bc[1] + a.z * bc[2]) / 6.0;
    }
    (vol, area)
}

fn inspect_brep(k: &makepad_csg_brep::kernel::Kernel, body: &mut Body) -> (usize, usize, usize, usize, usize, f64, f64) {
    let mut n_plane = 0usize;
    let mut n_bspline_planar = 0usize;
    let mut n_bspline_curved = 0usize;
    let mut n_offset = 0usize;
    let mut n_other = 0usize;
    let mut max_uv_gap_all = 0.0_f64;
    let mut max_uv_gap_planar_bspline = 0.0_f64;

    let fids = brep_p1::faces(body, None).unwrap();
    let mut is_planar_bspline = std::collections::HashSet::new();
    for &f in &fids {
        let s = body.face(f).unwrap().surface.as_ref().unwrap();
        match s.kind() {
            SurfaceKind::Plane(_) => n_plane += 1,
            SurfaceKind::BSpline(_) => {
                if s.is_planar(k, 1e-9).is_ok_and(|p| p.is_planar) {
                    n_bspline_planar += 1;
                    is_planar_bspline.insert(f);
                } else {
                    n_bspline_curved += 1;
                }
            }
            SurfaceKind::OffsetSurface(_) => n_offset += 1,
            _ => n_other += 1,
        }
    }

    for e in brep_p1::edges(body, None).unwrap() {
        let Ok(Some(c3)) = edge::curve(body, e) else { continue };
        let Ok(ivl3) = edge::interval(body, e) else { continue };
        for &eu in &body.edge(e).unwrap().edgeuses {
            let Some(uvc) = body.edgeuse(eu).unwrap().uv_trim_curve.as_ref() else { continue };
            let Ok(Some(fu)) = eu1::faceuse(body, eu) else { continue };
            let Some(f) = body.faceuse(fu).unwrap().face else { continue };
            let Some(surf) = body.face(f).unwrap().surface.as_ref() else { continue };
            let uivl = uvc.natural_interval();
            let mut gap = 0.0_f64;
            for i in 0..=40 {
                let frac = i as f64 / 40.0;
                let tu = uivl.min() + (uivl.max() - uivl.min()) * frac;
                let Ok(uv) = uvc.evaluate_point(k, tu) else { continue };
                let Ok(ps) = surf.evaluate_point(k, Point2::new(uv.x, uv.y)) else { continue };
                let t3a = ivl3.min() + (ivl3.max() - ivl3.min()) * frac;
                let t3b = ivl3.max() - (ivl3.max() - ivl3.min()) * frac;
                if let (Ok(pa), Ok(pb)) = (c3.evaluate_point(k, t3a), c3.evaluate_point(k, t3b)) {
                    gap = gap.max((ps - pa).length().min((ps - pb).length()));
                }
            }
            max_uv_gap_all = max_uv_gap_all.max(gap);
            if is_planar_bspline.contains(&f) {
                max_uv_gap_planar_bspline = max_uv_gap_planar_bspline.max(gap);
            }
        }
    }
    (n_plane, n_bspline_planar, n_bspline_curved, n_offset, n_other, max_uv_gap_all, max_uv_gap_planar_bspline)
}

#[test]
fn probe_loft_shell_reach() {
    struct Case {
        name: &'static str,
        sections_engine: Vec<ProfileSection>,
        sections_kernel: Vec<(Sketch, f64)>,
        is_constant_prism: bool,
        wall: f64,
        open_mode: u8, // 0=closed, 1=open top, 2=open bottom, 3=open both
        h: f64,
        hand_vol: Option<f64>,
        hand_area: Option<f64>,
    }

    let (v1, a1) = analytic_rect_loft_shell(16.0, 8.0, 30.0, 15.0, 40.0, 2.0, false);
    let (v2, a2) = analytic_rect_loft_shell(32.0, 16.0, 60.0, 30.0, 80.0, 4.0, false);
    let (v5, a5) = analytic_rect_loft_shell(80.0, 40.0, 150.0, 75.0, 200.0, 20.0, false);
    let (vthin, athin) = analytic_rect_loft_shell(32.0, 16.0, 60.0, 30.0, 80.0, 1.0, false);
    let (v2o, a2o) = analytic_rect_loft_shell(32.0, 16.0, 60.0, 30.0, 80.0, 4.0, true);
    let (vsteep, asteep) = analytic_rect_loft_shell(20.0, 10.0, 80.0, 20.0, 60.0, 3.0, false);
    let (vconst, aconst) = analytic_rect_loft_shell(32.0, 16.0, 32.0, 16.0, 80.0, 4.0, false);
    let (vsq, asq) = analytic_rect_loft_shell(32.0, 32.0, 60.0, 60.0, 80.0, 4.0, false);
    let vhex = analytic_hex_loft_shell(16.0, 30.0, 80.0, 4.0);
    // Open bottom (y=0 open, y=80 closed): cavity runs y in [0, 80-4] = [0, 76]!
    let v_open_bot = {
        let (x0, x1, z0, z1, h, t) = (16.0_f64, 30.0_f64, 8.0_f64, 15.0_f64, 80.0_f64, 4.0_f64);
        let (a, b) = ((x1 - x0) / h, (z1 - z0) / h);
        let (sa, sb) = ((1.0 + a * a).sqrt(), (1.0 + b * b).sqrt());
        let pv = |xo: f64, zo: f64, y1: f64, y2: f64| {
            4.0 * (xo * zo * (y2 - y1) + 0.5 * (xo * b + zo * a) * (y2 * y2 - y1 * y1) + (a * b / 3.0) * (y2.powi(3) - y1.powi(3)))
        };
        pv(x0, z0, 0.0, h) - pv(x0 - t * sa, z0 - t * sb, 0.0, h - t)
    };
    let v_closed = {
        let (x0, x1, z0, z1, h, t) = (16.0_f64, 30.0_f64, 8.0_f64, 15.0_f64, 80.0_f64, 4.0_f64);
        let (a, b) = ((x1 - x0) / h, (z1 - z0) / h);
        let (sa, sb) = ((1.0 + a * a).sqrt(), (1.0 + b * b).sqrt());
        let pv = |xo: f64, zo: f64, y1: f64, y2: f64| {
            4.0 * (xo * zo * (y2 - y1) + 0.5 * (xo * b + zo * a) * (y2 * y2 - y1 * y1) + (a * b / 3.0) * (y2.powi(3) - y1.powi(3)))
        };
        pv(x0, z0, 0.0, h) - pv(x0 - t * sa, z0 - t * sb, t, h - t)
    };
    let vround = analytic_round_frustum_shell(16.0, 30.0, 80.0, 4.0);

    let cases = vec![
        Case {
            name: "flat-1x-t2-open1",
            sections_engine: vec![rect_section(16.0, 8.0, 0.0), rect_section(30.0, 15.0, 40.0)],
            sections_kernel: vec![(sketch_rect(16.0, 8.0), 0.0), (sketch_rect(30.0, 15.0), 40.0)],
            is_constant_prism: false,
            wall: 2.0, open_mode: 1, h: 40.0, hand_vol: Some(v1), hand_area: Some(a1),
        },
        Case {
            name: "flat-2x-t4-open1",
            sections_engine: vec![rect_section(32.0, 16.0, 0.0), rect_section(60.0, 30.0, 80.0)],
            sections_kernel: vec![(sketch_rect(32.0, 16.0), 0.0), (sketch_rect(60.0, 30.0), 80.0)],
            is_constant_prism: false,
            wall: 4.0, open_mode: 1, h: 80.0, hand_vol: Some(v2), hand_area: Some(a2),
        },
        Case {
            name: "flat-5x-t20-open1",
            sections_engine: vec![rect_section(80.0, 40.0, 0.0), rect_section(150.0, 75.0, 200.0)],
            sections_kernel: vec![(sketch_rect(80.0, 40.0), 0.0), (sketch_rect(150.0, 75.0), 200.0)],
            is_constant_prism: false,
            wall: 20.0, open_mode: 1, h: 200.0, hand_vol: Some(v5), hand_area: Some(a5),
        },
        Case {
            name: "flat-2x-t1-open1",
            sections_engine: vec![rect_section(32.0, 16.0, 0.0), rect_section(60.0, 30.0, 80.0)],
            sections_kernel: vec![(sketch_rect(32.0, 16.0), 0.0), (sketch_rect(60.0, 30.0), 80.0)],
            is_constant_prism: false,
            wall: 1.0, open_mode: 1, h: 80.0, hand_vol: Some(vthin), hand_area: Some(athin),
        },
        Case {
            name: "flat-2x-t4-open-bot",
            sections_engine: vec![rect_section(32.0, 16.0, 0.0), rect_section(60.0, 30.0, 80.0)],
            sections_kernel: vec![(sketch_rect(32.0, 16.0), 0.0), (sketch_rect(60.0, 30.0), 80.0)],
            is_constant_prism: false,
            wall: 4.0, open_mode: 2, h: 80.0, hand_vol: Some(v_open_bot), hand_area: None,
        },
        Case {
            name: "flat-2x-t4-closed",
            sections_engine: vec![rect_section(32.0, 16.0, 0.0), rect_section(60.0, 30.0, 80.0)],
            sections_kernel: vec![(sketch_rect(32.0, 16.0), 0.0), (sketch_rect(60.0, 30.0), 80.0)],
            is_constant_prism: false,
            wall: 4.0, open_mode: 0, h: 80.0, hand_vol: Some(v_closed), hand_area: None,
        },
        Case {
            name: "flat-steep-t3-open1",
            sections_engine: vec![rect_section(20.0, 10.0, 0.0), rect_section(80.0, 20.0, 60.0)],
            sections_kernel: vec![(sketch_rect(20.0, 10.0), 0.0), (sketch_rect(80.0, 20.0), 60.0)],
            is_constant_prism: false,
            wall: 3.0, open_mode: 1, h: 60.0, hand_vol: Some(vsteep), hand_area: Some(asteep),
        },
        Case {
            name: "flat-square-t4-open1",
            sections_engine: vec![rect_section(32.0, 32.0, 0.0), rect_section(60.0, 60.0, 80.0)],
            sections_kernel: vec![(sketch_rect(32.0, 32.0), 0.0), (sketch_rect(60.0, 60.0), 80.0)],
            is_constant_prism: false,
            wall: 4.0, open_mode: 1, h: 80.0, hand_vol: Some(vsq), hand_area: Some(asq),
        },
        Case {
            name: "flat-hex-t4-open1",
            sections_engine: vec![hex_section(16.0, 0.0), hex_section(30.0, 80.0)],
            sections_kernel: vec![(sketch_hex(16.0), 0.0), (sketch_hex(30.0), 80.0)],
            is_constant_prism: false,
            wall: 4.0, open_mode: 1, h: 80.0, hand_vol: Some(vhex), hand_area: None,
        },
        Case {
            name: "flat-const-t4-open1",
            sections_engine: vec![rect_section(32.0, 16.0, 0.0), rect_section(32.0, 16.0, 80.0)],
            sections_kernel: vec![(sketch_rect(32.0, 16.0), 0.0), (sketch_rect(32.0, 16.0), 80.0)],
            is_constant_prism: true,
            wall: 4.0, open_mode: 1, h: 80.0, hand_vol: Some(vconst), hand_area: Some(aconst),
        },
        Case {
            name: "round-taper-t4-open1",
            sections_engine: vec![circle_section(16.0, 0.0), circle_section(30.0, 80.0)],
            sections_kernel: vec![(sketch_circle(16.0), 0.0), (sketch_circle(30.0), 80.0)],
            is_constant_prism: false,
            wall: 4.0, open_mode: 1, h: 80.0, hand_vol: Some(vround), hand_area: None,
        },
    ];
    let _ = (v2o, a2o);

    println!("case\texact\tplane\tbs_plan\tbs_curv\toffset\tother\tmax_uv_gap\tmax_uv_gap_pbs\tkernel_vol\tvol_err\tfine_tess_vol\thand_vol\tdiff_k_tess\tdiff_k_hand\tkernel_area\tarea_err\tfine_tess_area\tdiff_a_tess\tshown_vol\tratio_v_err\ttess_chord\ttess_tris");
    let (u, v, w) = plane_frame(makepad_csg_graph::Plane::Xz);
    for c in cases {
        let mut open = Vec::new();
        if c.open_mode == 1 || c.open_mode == 3 {
            open.push(FacePick { point: [0.0, c.h, 0.0], normal: [0.0, 1.0, 0.0] });
        }
        if c.open_mode == 2 || c.open_mode == 3 {
            open.push(FacePick { point: [0.0, 0.0, 0.0], normal: [0.0, -1.0, 0.0] });
        }
        let solid = Solid::Shell {
            solid: Box::new(Solid::Loft { sections: c.sections_engine }),
            thickness: c.wall,
            open,
        };
        let mesh = MeshEngine::new().build_within(&solid, Duration::from_secs(120)).unwrap();
        if !mesh.exact {
            println!("{}\tfalse\tAPPROX: {:?}", c.name, mesh.approximation_reason());
            continue;
        }
        let ve = mesh.volume_error().unwrap();
        let ae = mesh.area_error().unwrap();
        let sv = mesh.shown_volume(0.0);

        // Direct kernel B-rep for surface inspection & fine tessellation
        let mut k = new_kernel();
        let mk_frame = |at: f64| Frame {
            origin: [w.x * at, w.y * at, w.z * at],
            u: [u.x, u.y, u.z],
            v: [v.x, v.y, v.z],
        };
        let stock = if c.is_constant_prism {
            ops::extrude(&mut k, &c.sections_kernel[0].0, &mk_frame(0.0), [w.x, w.y, w.z], c.h).unwrap()
        } else {
            let secs: Vec<_> = c.sections_kernel.iter().map(|(s, y)| (s.clone(), mk_frame(*y))).collect();
            let deg = (secs.len() - 1).min(3);
            ops::loft(&mut k, &secs, deg).unwrap()
        };
        let mut stock_mut = stock.clone();
        let mut open_ids = Vec::new();
        for f in brep_p1::faces(&stock_mut, None).unwrap() {
            if let Some(n) = tess::face_kind(&k, &mut stock_mut, f).unwrap().1 {
                if ((c.open_mode == 1 || c.open_mode == 3) && n[1] > 0.99)
                    || ((c.open_mode == 2 || c.open_mode == 3) && n[1] < -0.99)
                {
                    open_ids.push(f);
                }
            }
        }
        let mut shelled = ops::shell(&mut k, &stock, c.wall, &open_ids).unwrap();
        let (kv, ka) = volume_area(&k, &mut shelled, 1e-9).unwrap();
        let (np, nbsp, nbsc, noff, noth, gap_all, gap_pbs) = inspect_brep(&k, &mut shelled);
        let tm = tess::tessellate(&k, &mut shelled, &TessOptions { chord: 0.002, max_triangles: 4_000_000 }).unwrap();
        let (tv, ta) = tess_vol_area(&tm);
        let _ = (kv, ka, c.hand_area);
        let diff_kt = mesh.volume - tv;
        let diff_kh = c.hand_vol.map(|hv| mesh.volume - hv);
        println!(
            "{}\ttrue\t{np}\t{nbsp}\t{nbsc}\t{noff}\t{noth}\t{gap_all:.3e}\t{gap_pbs:.3e}\t{:.9}\t{ve:.3e}\t{tv:.9}\t{}\t{diff_kt:+.6e}\t{}\t{:.9}\t{ae:.3e}\t{ta:.9}\t{:+.6e}\t{:.3}\t{:.2e}\t{:.4}\t{}",
            c.name,
            mesh.volume,
            c.hand_vol.map_or_else(|| "-".into(), |x| format!("{x:.9}")),
            diff_kh.map_or_else(|| "-".into(), |x| format!("{x:+.6e}")),
            mesh.area,
            mesh.area - ta,
            sv.shown(),
            diff_kt.abs() / ve.max(1e-30),
            tm.chord,
            tm.mesh.triangles.len(),
        );
    }
}
