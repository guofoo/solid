//! Review DW: verify Findings 1, 2, 3 on whole-side welds (where base PASSES
//! via whole-skin charge and trial FAILS via tight planar::local), plus check
//! the engineer's two changelog sentences on both trees.
use solid_engine::{Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid, shown_step};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::PI;
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

fn built(solid: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "trial".into())
}

fn out_dir() -> String {
    "/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferfit1/r4".into()
}

fn chamfer_at(d: &mut Document, target: ItemId, size: f64, p: [f64; 3]) -> ItemId {
    let m = built(&d.tagged_solid_of(target).unwrap()).unwrap();
    let ix = m.edge_at(p).expect("edge_at");
    let ch = d.chamfer(target, size, vec![p]).unwrap();
    d.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
    ch
}

fn poly_area_moment(pts: &[[f64; 2]]) -> (f64, [f64; 2], f64) {
    let mut a = 0.0;
    let mut mx = 0.0;
    let mut my = 0.0;
    let mut perim = 0.0;
    for i in 0..pts.len() {
        let [x0, y0] = pts[i];
        let [x1, y1] = pts[(i + 1) % pts.len()];
        let cr = x0 * y1 - x1 * y0;
        a += cr;
        mx += (x0 + x1) * cr;
        my += (y0 + y1) * cr;
        perim += (x1 - x0).hypot(y1 - y0);
    }
    a *= 0.5;
    (a, [mx / 6.0, my / 6.0], perim)
}

#[test]
fn dw_regressions_and_changelog() {
    let path = format!("{}/{}-regressions.tsv", out_dir(), tag());
    let mut f = std::fs::File::create(&path).unwrap();
    writeln!(
        f,
        "case\troute\tv_raw\tv_err\tv_step\tv_hand\tv_ok\ta_raw\ta_err\ta_step\ta_hand\ta_ok\tc_miss\tc_err\tc_ok"
    )
    .unwrap();

    let mut report = |name: &str, d: &Document, id: ItemId, v_hand: f64, a_hand: f64, c_hand: [f64; 3]| {
        let m = built(&d.tagged_solid_of(id).unwrap()).unwrap();
        let route = if m.exact { "exact" } else { "about" };
        let v = m.shown_volume(0.0);
        let a = m.shown_area(0.0);
        let (c, dc) = m.shown_centre(0.0);
        if name.ends_with("_single") {
            let world=d.world_matrix(id);
            let mapped:[f64;3]=std::array::from_fn(|i|world[i][3]+(0..3).map(|j|world[i][j]*c[j]).sum::<f64>());
            eprintln!("ROOT {c:?} {mapped:?} {c_hand:?} {dc}");
            assert!((0..3).all(|i|(mapped[i]-c_hand[i]).abs()<=dc));
        }
        let cm = (0..3).map(|i| (c[i] - c_hand[i]).abs()).fold(0.0_f64, f64::max);
        let vok = (v.value - v_hand).abs() <= v.error;
        let aok = (a.value - a_hand).abs() <= a.error;
        let cok = cm <= dc;
        writeln!(
            f,
            "{name}\t{route}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{vok}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{aok}\t{:.12e}\t{:.12e}\t{cok}",
            v.value, v.error, shown_step(v.error), v_hand,
            a.value, a.error, shown_step(a.error), a_hand,
            cm, dc,
        )
        .unwrap();
        eprintln!(
            "[{}] {name}: {route} v={:.9}±{:.3e} (s={}) hand={:.9} vok={vok} | a={:.9}±{:.3e} hand={:.9} aok={aok} | cm={:.3e}±{:.3e} cok={cok}",
            tag(), v.value, v.error, shown_step(v.error), v_hand,
            a.value, a.error, a_hand, cm, dc
        );
    };

    // 1a. Finding 1 on WHOLE-SIDE WELD: upright (l=20, w=1.5, h=200) on Plane::Xz, s=1.49999,
    // rotated +90° about X into a separated Union!
    // Base detects whole-side weld (width=1.5) and covers with whole-skin charge (PASSES!).
    // Trial replaces with planar::local computed on Xz (n_z=0 on gap => tiny local!), then rotates -> FAILS!
    {
        let s = 1.49999;
        let pts = [[0.0, 0.0], [20.0, 0.0], [20.0, 1.5], [16.0, 10.0], [0.0, 10.0]];
        let pts_cut = [[0.0, 0.0], [20.0 - s, 0.0], [20.0, s], [20.0, 1.5], [16.0, 10.0], [0.0, 10.0]];
        let (a2, [mx, my], p2) = poly_area_moment(&pts_cut);
        let v1 = a2 * 200.0;
        let ar1 = 2.0 * a2 + p2 * 200.0;
        let cx1 = mx / a2;
        let cy1 = my / a2;
        let cz1 = 100.0;

        let build_xz = |d: &mut Document| -> ItemId {
            let sk = d.add_sketch(Plane::Xz);
            let segs = vec![
                Segment::Line { to: pts[1] },
                Segment::Line { to: pts[2] },
                Segment::Line { to: pts[3] },
                Segment::Line { to: pts[4] },
                Segment::Line { to: pts[0] },
            ];
            d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
            let ex = d.extrude(sk, 200.0).unwrap();
            // Plane::Xz maps sketch (u,v) -> (u, 0, -v), extrude along +Y (0..200)
            chamfer_at(d, ex, s, [20.0, 100.0, 0.0])
        };

        let mut d = Document::new();
        let c1 = build_xz(&mut d);
        let c2 = build_xz(&mut d);
        d.set_rotation(c1, [90.0, 0.0, 0.0]);
        d.set_rotation(c2, [90.0, 0.0, 0.0]);
        d.set_position(c2, [50.0, 0.0, 0.0]);
        let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
        // Plane::Xz: (u,v,h) -> (u, h, -v). Rotate +90° about X: (x,y,z) -> (x, -z, y) = (u, v, h)!
        report("F1_whole_side_RotateXz90_Union", &d, u, 2.0 * v1, 2.0 * ar1, [cx1 + 25.0, cy1, cz1]);

        // Also single Xz rotated via Linear pattern? No, single Xz placed rotated:
        let mut d2 = Document::new();
        let c0 = build_xz(&mut d2);
        d2.set_rotation(c0, [90.0, 0.0, 0.0]);
        report("F1_whole_side_RotateXz90_single", &d2, c0, v1, ar1, [cx1, cy1, cz1]);
    }

    // 1b. Finding 1 on WHOLE-SIDE WELD: upright (l=20, w=1.5, h=20) on Plane::Xy, s=1.499955,
    // Linear pattern 2 copies spaced 2000 mm along Z!
    {
        let s = 1.499955;
        let pts = [[0.0, 0.0], [20.0, 0.0], [20.0, 1.5], [16.0, 10.0], [0.0, 10.0]];
        let pts_cut = [[0.0, 0.0], [20.0 - s, 0.0], [20.0, s], [20.0, 1.5], [16.0, 10.0], [0.0, 10.0]];
        let (a2, [mx, my], p2) = poly_area_moment(&pts_cut);
        let v1 = a2 * 20.0;
        let ar1 = 2.0 * a2 + p2 * 20.0;
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        let segs = vec![
            Segment::Line { to: pts[1] },
            Segment::Line { to: pts[2] },
            Segment::Line { to: pts[3] },
            Segment::Line { to: pts[4] },
            Segment::Line { to: pts[0] },
        ];
        d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
        let ex = d.extrude(sk, 20.0).unwrap();
        let ch = chamfer_at(&mut d, ex, s, [20.0, 0.0, 10.0]);
        let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::Z, spacing: 2000.0, count: 2 }).unwrap();
        d.set_whole_body(pat, true);
        report("F1_whole_side_LinearZ2000", &d, pat, 2.0 * v1, 2.0 * ar1, [mx / a2, my / a2, 1010.0]);
    }

    // 2. Finding 3 on WHOLE-SIDE WELD: 30x12x20 prism with 2.0 mm side step (whole-side weld!)
    // + two crossing cylinders cut on back wall (y=12, z=10) creating fitted-trim doubt ~3.4e-4!
    {
        let pts = [[0.0, 0.0], [30.0, 0.0], [30.0, 2.0], [24.0, 12.0], [0.0, 12.0]];
        let build_stock = |d: &mut Document| -> ItemId {
            let sk = d.add_sketch(Plane::Xy);
            let segs = vec![
                Segment::Line { to: pts[1] },
                Segment::Line { to: pts[2] },
                Segment::Line { to: pts[3] },
                Segment::Line { to: pts[4] },
                Segment::Line { to: pts[0] },
            ];
            d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            // Two crossing cylinders wholly inside x in [6,14], y in [5,12], z in [6,14]
            let c1 = d.add(ShapeKind::Cylinder);
            d.set_shape(c1, Shape::Cylinder { radius: 2.5, height: 10.0 });
            d.set_position(c1, [10.0, 10.0, 10.0]);
            let c2 = d.add(ShapeKind::Cylinder);
            d.set_shape(c2, Shape::Cylinder { radius: 2.0, height: 10.0 });
            d.set_rotation(c2, [0.0, 0.0, 90.0]);
            d.set_position(c2, [10.0, 10.0, 10.0]);
            let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
            d.combine(CombineMode::Cut, &[ex, u]).unwrap()
        };
        // Control at s=2.0 gives exact stock-less-cross-cylinders reference; better: compute exact hand
        // using Steinmetz / Simpson integral of crossing cylinders? Wait: we know the crossing cylinders
        // don't touch the bevel, so compute stock_base_hand analytically by Simpson's rule (same as dw_item2_3):
        let (a0, [mx0, my0], p0) = poly_area_moment(&pts);
        let v_prism = a0 * 20.0;
        let a_prism = 2.0 * a0 + p0 * 20.0;
        // Actually use control at s=1.0 (far from weld) to cross-check? No, build crossing-cylinders on x=[10],y=[12]
        // Wait: in dw_item2_3 `curved_inside_fitted_trim`, we cut a boss of two crossing cylinders sticking OUT of y=12
        // or cut two cylinders through x=10, z=10, y=10..12! Let's use the EXACT crossing-cylinder geometry from dw_item2_3
        // (`r1=2, r2=2` along Y and X at `(15, 10, 10)`, Steinmetz intersection volume = `16/3 * r^3`, area = `16 * r^2`)
        // Wait: let's just union a known sphere? No, crossing cylinders of equal radius r=2.0 centered at (10, 12, 10)
        // along Z (h=8, z in [6,14], half outside y>12) and X (h=8, x in [6,14], half outside y>12) -> exact closed form!
        // Cylinder 1 along Z: radius r=2, height 8, center (10, 12, 10). Inside y <= 12 is half-cylinder: vol = 0.5*pi*r^2*8 = 16*pi.
        // Cylinder 2 along X: radius r=2, height 8, center (10, 12, 10). Inside y <= 12 is half-cylinder: vol = 16*pi.
        // Intersection of two perpendicular r=2 cylinders: full Steinmetz volume = 16/3 * r^3 = 128/3; half (y <= 12) = 64/3!
        // Intersection surface area (full) = 16 * r^2 = 64; half (y <= 12) = 32!
        // Cut from back face y = 12:
        //   V_cut = 16*pi + 16*pi - 64/3 = 32*pi - 64/3
        //   Removed area on y=12 plane = 2 * (4*8) - 4*4 = 64 - 16 = 48 (two 4x8 rectangles overlapping in a 4x4 square!)
        //   Added curved wall area inside y<=12 = 2 * (pi*r*8) - 32 = 32*pi - 32
        //   Added 4 semicircular end-caps (2 on C1 at z=6,14; 2 on C2 at x=6,14) = 4 * (0.5*pi*r^2) = 8*pi
        //   Net dA = (32*pi - 32) + 8*pi - 48 = 40*pi - 80!
        //   Centre of the symmetric cut is at x=10, z=10, y_c:
        //     half-cyl centroid y = 12 - 4r/(3*pi), Steinmetz half centroid y = 12 - 3r/8!
        //     my_cut = 2*(16*pi)*(12 - 8/(3*pi)) - (64/3)*(12 - 0.75)
        let r = 2.0_f64;
        let v_cut_cyl = 32.0 * PI - 64.0 / 3.0;
        let da_cyl = 40.0 * PI - 80.0;
        let my_cut_cyl = 32.0 * PI * (12.0 - 4.0 * r / (3.0 * PI)) - (64.0 / 3.0) * (12.0 - 3.0 * r / 8.0);
        let mx_cut_cyl = v_cut_cyl * 10.0;
        let mz_cut_cyl = v_cut_cyl * 10.0;

        for (label, s) in [
            ("F3_whole_side_fitted_ctrl", 2.0),
            ("F3_whole_side_fitted_-45nm", 1.999955),
            ("F3_whole_side_fitted_-30nm", 1.999970),
            ("F3_whole_side_fitted_+10nm", 2.000010),
            ("F3_whole_side_fitted_+30nm", 2.000030),
            ("F3_whole_side_fitted_+45nm", 2.000045),
        ] {
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            let segs = vec![
                Segment::Line { to: pts[1] },
                Segment::Line { to: pts[2] },
                Segment::Line { to: pts[3] },
                Segment::Line { to: pts[4] },
                Segment::Line { to: pts[0] },
            ];
            d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let c1 = d.add(ShapeKind::Cylinder);
            d.set_shape(c1, Shape::Cylinder { radius: r, height: 8.0 });
            d.set_rotation(c1, [90.0, 0.0, 0.0]); // axis along Z!
            d.set_position(c1, [10.0, 12.0, 10.0]);
            let c2 = d.add(ShapeKind::Cylinder);
            d.set_shape(c2, Shape::Cylinder { radius: r, height: 8.0 });
            d.set_rotation(c2, [0.0, 0.0, 90.0]); // axis along X!
            d.set_position(c2, [10.0, 12.0, 10.0]);
            let cut1 = d.combine(CombineMode::Cut, &[ex, c1]).unwrap();
            let stock = d.combine(CombineMode::Cut, &[cut1, c2]).unwrap();
            let ch = chamfer_at(&mut d, stock, s, [30.0, 0.0, 10.0]);

            let se = s.min(2.0);
            let pts_c = [[0.0, 0.0], [30.0 - se, 0.0], [30.0, se], [30.0, 2.0], [24.0, 12.0], [0.0, 12.0]];
            let (ac, [mxc, myc], pc) = poly_area_moment(&pts_c);
            let vh = ac * 20.0 - v_cut_cyl;
            let ah = 2.0 * ac + pc * 20.0 + da_cyl;
            let ch_pt = [
                (mxc * 20.0 - mx_cut_cyl) / vh,
                (myc * 20.0 - my_cut_cyl) / vh,
                (ac * 20.0 * 10.0 - mz_cut_cyl) / vh,
            ];
            let _ = (v_prism, a_prism, mx0, my0, build_stock);
            report(label, &d, ch, vh, ah, ch_pt);
        }
    }

    // 3. Engineer's two changelog sentences:
    //    (a) V-notch at Size 1.999955 ("reads 2340.0 mm³ and covers 2340.002700 instead of reporting 2339.996")
    {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        let pts = [[0.0, 0.0], [30.0, 0.0], [30.0, 6.0], [15.0, 2.0], [0.0, 6.0]];
        let segs = vec![
            Segment::Line { to: pts[1] },
            Segment::Line { to: pts[2] },
            Segment::Line { to: pts[3] },
            Segment::Line { to: pts[4] },
            Segment::Line { to: pts[0] },
        ];
        d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
        let ex = d.extrude(sk, 20.0).unwrap();
        let s = 1.999955;
        let ch = chamfer_at(&mut d, ex, s, [15.0, 0.0, 0.0]);
        let vh = 2400.0 - 15.0 * s * s;
        let ah = 2.0 * 120.0 + (30.0 + 12.0 + 2.0 * 15.0_f64.hypot(4.0)) * 20.0 + (30.0 * s * (2.0_f64.sqrt() - 2.0) - s * s);
        report("CL_vnotch_1.999955", &d, ch, vh, ah, [15.0, 2.205128, 10.239316]);
    }
    //    (b) 2 m stock at Size 14.99995 ("volume step falls from 10,000 to 100 mm³")
    {
        let s = 14.99995;
        let pts = [[0.0, 0.0], [2000.0, 0.0], [2000.0, 15.0], [1600.0, 1000.0], [0.0, 1000.0]];
        let pts_c = [[0.0, 0.0], [2000.0 - s, 0.0], [2000.0, s], [2000.0, 15.0], [1600.0, 1000.0], [0.0, 1000.0]];
        let (ac, [mxc, myc], pc) = poly_area_moment(&pts_c);
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        let segs = vec![
            Segment::Line { to: pts[1] },
            Segment::Line { to: pts[2] },
            Segment::Line { to: pts[3] },
            Segment::Line { to: pts[4] },
            Segment::Line { to: pts[0] },
        ];
        d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
        let ex = d.extrude(sk, 2000.0).unwrap();
        let ch = chamfer_at(&mut d, ex, s, [2000.0, 0.0, 1000.0]);
        report("CL_size_2000mm_14.99995", &d, ch, ac * 2000.0, 2.0 * ac + pc * 2000.0, [mxc / ac, myc / ac, 1000.0]);
    }
}
