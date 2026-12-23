//! Review DW Round 2, Item 4: One step to the side of what round 4 generated.
//! Tests both a local-charge stock (V-notch) and a whole-skin stock (V-notch with
//! through-hole) — plus whole-side upright after 20 m+ copies + Cut — against
//! independent analytical hand figures on both trial and base.
use solid_engine::{FacePick, Mesh, MeshEngine, Outline, P3, Plane, Plane3, Segment, Solid, shown_step};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::{PI, SQRT_2};
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

#[path = "support/temp_place.rs"]
mod temp_place;
use temp_place::TempPlace;

#[derive(Clone, Copy, Debug)]
struct Hand {
    v: f64,
    a: f64,
    c: P3,
}

fn built(solid: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "r2-trial".into())
}

fn out_path() -> String {
    format!(
        "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/r2/tables/{}-item4-side.tsv",
        tag()
    )
}

fn rot_xyz(p: P3, deg: [f64; 3]) -> P3 {
    let (sx, cx) = deg[0].to_radians().sin_cos();
    let (sy, cy) = deg[1].to_radians().sin_cos();
    let (sz, cz) = deg[2].to_radians().sin_cos();
    // Same Rz * Ry * Rx order as facade placement_axes
    let x = [cz * cy, sz * cy, -sy];
    let y = [cz * sy * sx - sz * cx, sz * sy * sx + cz * cx, cy * sx];
    let z = [cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx];
    [
        x[0] * p[0] + y[0] * p[1] + z[0] * p[2],
        x[1] * p[0] + y[1] * p[1] + z[1] * p[2],
        x[2] * p[0] + y[2] * p[1] + z[2] * p[2],
    ]
}

fn add_p3(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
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

// Analytical V-notch stock (30 x 6 x 20, notch tip at (15, 2)) chamfered on (0,0,0)-(30,0,0) at Size s <= 2
fn vnotch_hand(s: f64, skin: bool) -> Hand {
    let pts = [[0.0, 0.0], [30.0, 0.0], [30.0, 6.0], [15.0, 2.0], [0.0, 6.0]];
    let (a0, [mx0, my0], p0) = poly_area_moment(&pts);
    let h = 20.0;
    let v0 = a0 * h;
    let ar0 = 2.0 * a0 + p0 * h;
    // Chamfer cut along x in [0, 30], y + z <= s (for s <= 2, notch tip is at y=2 so full triangle prism!)
    let vc = 30.0 * 0.5 * s * s;
    let mxc = vc * 15.0;
    let myc = vc * (s / 3.0);
    let mzc = vc * (s / 3.0);
    let da_ch = 30.0 * s * (SQRT_2 - 2.0) - s * s;
    let mut v = v0 - vc;
    let mut mx = mx0 * h - mxc;
    let mut my = my0 * h - myc;
    let mut mz = v0 * (h / 2.0) - mzc;
    let mut a = ar0 + da_ch;
    if skin {
        // Through-hole dia 1.0 (r = 0.5) at (4.0, 3.5), full height 20
        let r = 0.5_f64;
        let vh = PI * r * r * h;
        v -= vh;
        mx -= vh * 4.0;
        my -= vh * 3.5;
        mz -= vh * (h / 2.0);
        a += 2.0 * PI * r * h - 2.0 * PI * r * r;
    }
    Hand { v, a, c: [mx / v, my / v, mz / v] }
}

fn build_vnotch(d: &mut Document, s: f64, skin: bool) -> (ItemId, Hand) {
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [0.0, 0.0],
            segments: vec![
                Segment::Line { to: [30.0, 0.0] },
                Segment::Line { to: [30.0, 6.0] },
                Segment::Line { to: [15.0, 2.0] },
                Segment::Line { to: [0.0, 6.0] },
                Segment::Line { to: [0.0, 0.0] },
            ],
        },
    )
    .unwrap();
    let ex = d.extrude(sk, 20.0).unwrap();
    let base = if skin {
        d.hole(
            ex,
            1.0,
            None,
            FacePick {
                point: [4.0, 3.5, 20.0],
                normal: [0.0, 0.0, 1.0],
            },
        )
        .unwrap()
    } else {
        ex
    };
    let ch = d.chamfer(base, s, vec![[15.0, 0.0, 0.0]]).unwrap();
    (ch, vnotch_hand(s, skin))
}

fn upright_hand(s: f64) -> Hand {
    let pts = [[0.0, 0.0], [20.0 - s, 0.0], [20.0, s], [20.0, 1.5], [16.0, 10.0], [0.0, 10.0]];
    let (a2, [mx, my], p2) = poly_area_moment(&pts);
    let h = 200.0;
    Hand {
        v: a2 * h,
        a: 2.0 * a2 + p2 * h,
        c: [mx / a2, my / a2, h / 2.0],
    }
}

fn build_upright_xy(d: &mut Document, s: f64) -> (ItemId, Hand) {
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [0.0, 0.0],
            segments: vec![
                Segment::Line { to: [20.0, 0.0] },
                Segment::Line { to: [20.0, 1.5] },
                Segment::Line { to: [16.0, 10.0] },
                Segment::Line { to: [0.0, 10.0] },
                Segment::Line { to: [0.0, 0.0] },
            ],
        },
    )
    .unwrap();
    let ex = d.extrude(sk, 200.0).unwrap();
    let ch = d.chamfer(ex, s, vec![[20.0, 0.0, 100.0]]).unwrap();
    (ch, upright_hand(s))
}

fn add_disjoint(a: Hand, b: Hand) -> Hand {
    let v = a.v + b.v;
    Hand {
        v,
        a: a.a + b.a,
        c: [
            (a.c[0] * a.v + b.c[0] * b.v) / v,
            (a.c[1] * a.v + b.c[1] * b.v) / v,
            (a.c[2] * a.v + b.c[2] * b.v) / v,
        ],
    }
}

fn mirror_hand(h: Hand, axis: usize, offset: f64, keep: bool) -> Hand {
    let mut c2 = h.c;
    c2[axis] = 2.0 * offset - c2[axis];
    let img = Hand { v: h.v, a: h.a, c: c2 };
    if keep { add_disjoint(h, img) } else { img }
}

fn rot_about_axis_point(p: P3, axis: Axis, center: P3, deg: f64) -> P3 {
    let q = [p[0] - center[0], p[1] - center[1], p[2] - center[2]];
    let r = match axis {
        Axis::X => rot_xyz(q, [deg, 0.0, 0.0]),
        Axis::Y => rot_xyz(q, [0.0, deg, 0.0]),
        Axis::Z => rot_xyz(q, [0.0, 0.0, deg]),
    };
    add_p3(r, center)
}

#[test]
fn item4_side_motions() {
    let place = TempPlace::new("r2-item4-side");
    let mut f = std::fs::File::create(out_path()).unwrap();
    writeln!(
        f,
        "case\tpass\troute\tv_raw\tv_err\tv_step\tv_hand\tv_ok\ta_raw\ta_err\ta_step\ta_hand\ta_ok\tc_miss\tc_err\tc_ok\treopen_same\treason"
    )
    .unwrap();

    let mut total = 0usize;
    let mut misses = 0usize;
    let mut check = |name: &str, mut d: Document, id: ItemId, hand: Hand, apply_root_pose: bool| {
        let path = place.join("case.solid.unchecked");
        let mut first_bits: Option<[u64; 8]> = None;
        for pass in ["built", "reopen"] {
            if pass == "reopen" {
                d.save(&path).unwrap();
                d = Document::open(&path).unwrap();
            }
            let mut solid = d.tagged_solid_of(id).unwrap();
            if apply_root_pose {
                let it = d.item(id).unwrap();
                solid = Solid::Placed {
                    solid: Box::new(solid),
                    position: it.position,
                    rotation: it.rotation,
                };
            }
            total += 1;
            match built(&solid) {
                Ok(m) => {
                    let route = if m.exact { "exact" } else { "about" };
                    let v = m.shown_volume(0.0);
                    let a = m.shown_area(0.0);
                    let (c, dc) = m.shown_centre(0.0);
                    let cm = (0..3).map(|i| (c[i] - hand.c[i]).abs()).fold(0.0_f64, f64::max);
                    let vok = (v.value - hand.v).abs() <= v.error;
                    let aok = (a.value - hand.a).abs() <= a.error;
                    let cok = cm <= dc;
                    let bits = [v.value, v.error, a.value, a.error, c[0], c[1], c[2], dc].map(f64::to_bits);
                    let same = match first_bits {
                        None => {
                            first_bits = Some(bits);
                            "-"
                        }
                        Some(b) => if b == bits { "true" } else { "false" },
                    };
                    let reason = m.approximation_reason().unwrap_or("-");
                    writeln!(
                        f,
                        "{name}\t{pass}\t{route}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{vok}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{aok}\t{:.12e}\t{:.12e}\t{cok}\t{same}\t{reason}",
                        v.value, v.error, shown_step(v.error), hand.v,
                        a.value, a.error, shown_step(a.error), hand.a,
                        cm, dc,
                    )
                    .unwrap();
                    if !(vok && aok && cok) {
                        misses += 1;
                        eprintln!(
                            "  MISS [{}] {name} ({pass} {route}): v={:.6}±{:.3e} hand={:.6} ({vok}) | a={:.6}±{:.3e} hand={:.6} ({aok}) | cm={:.3e}±{:.3e} ({cok})",
                            tag(), v.value, v.error, hand.v, a.value, a.error, hand.a, cm, dc
                        );
                    }
                }
                Err(e) => {
                    writeln!(f, "{name}\t{pass}\trefused\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t-\t{}", hand.v, hand.a, e.message.replace('\t', " ")).unwrap();
                }
            }
        }
    };

    let s = 1.999955;

    for skin in [false, true] {
        let sk_lbl = if skin { "skin" } else { "local" };

        // 1. Turns about TWO axes at once (single placed & separated Union)
        for (lbl, rot) in [
            ("rot2_xy_30_45", [30.0, 45.0, 0.0]),
            ("rot2_xz_37_53", [37.0, 0.0, 53.0]),
            ("rot2_yz_25_60", [0.0, 25.0, 60.0]),
        ] {
            // Single
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            d.set_rotation(ch, rot);
            let h1 = Hand { v: h.v, a: h.a, c: rot_xyz(h.c, rot) };
            check(&format!("{sk_lbl}_{lbl}_single"), d, ch, h1, true);

            // Separated Union of two rotated copies
            let mut d = Document::new();
            let (c1, h) = build_vnotch(&mut d, s, skin);
            d.set_rotation(c1, rot);
            let c2 = d.duplicate(&[c1])[0];
            d.set_rotation(c2, rot);
            d.set_position(c2, [0.0, 0.0, 120.0]);
            let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
            let h1 = Hand { v: h.v, a: h.a, c: rot_xyz(h.c, rot) };
            let h2 = Hand { v: h.v, a: h.a, c: add_p3(h1.c, [0.0, 0.0, 120.0]) };
            check(&format!("{sk_lbl}_{lbl}_union"), d, u, add_disjoint(h1, h2), false);
        }

        // 2. Turn of 37° about one axis with a move along ANOTHER axis (single & Pattern)
        for (lbl, rot, shift, axis, sp) in [
            ("rotX37_moveY", [37.0, 0.0, 0.0], [0.0, 150.0, 0.0], Axis::Y, 150.0),
            ("rotY37_moveZ", [0.0, 37.0, 0.0], [0.0, 0.0, 250.0], Axis::Z, 250.0),
            ("rotZ37_moveX", [0.0, 0.0, 37.0], [180.0, 0.0, 0.0], Axis::X, 180.0),
        ] {
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            d.set_rotation(ch, rot);
            d.set_position(ch, shift);
            let h1 = Hand { v: h.v, a: h.a, c: add_p3(rot_xyz(h.c, rot), shift) };
            check(&format!("{sk_lbl}_{lbl}_single"), d, ch, h1, true);

            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            d.set_rotation(ch, rot);
            let pat = d.pattern(ch, PatternKind::Linear { axis, spacing: sp, count: 2 }).unwrap();
            d.set_whole_body(pat, true);
            let hr = Hand { v: h.v, a: h.a, c: rot_xyz(h.c, rot) };
            let h2 = Hand { v: h.v, a: h.a, c: add_p3(hr.c, shift) };
            check(&format!("{sk_lbl}_{lbl}_pat"), d, pat, add_disjoint(hr, h2), false);
        }

        // 3. Mirror with non-zero offset from its plane (keep=false and keep=true, all 3 planes)
        for (lbl, plane, axis_i, off) in [
            ("mir_Xz_m12.5", Plane3::Xz, 1, -12.5),
            ("mir_Xz_p25", Plane3::Xz, 1, 25.0),
            ("mir_Yz_m17.3", Plane3::Yz, 0, -17.3),
            ("mir_Xy_m8.7", Plane3::Xy, 2, -8.7),
        ] {
            for keep in [false, true] {
                let mut d = Document::new();
                let (ch, h) = build_vnotch(&mut d, s, skin);
                let mir = d.mirror_with_mode(ch, plane, off, keep, true).unwrap();
                check(
                    &format!("{sk_lbl}_{lbl}_keep{keep}"),
                    d,
                    mir,
                    mirror_hand(h, axis_i, off, keep),
                    false,
                );
            }
        }

        // 4. Pattern of a Mirror AND Mirror of a Pattern
        {
            // Pattern of a Mirror (mirror across Xz at -12.5 keep=true, then Linear along Z by 200)
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            let mir = d.mirror_with_mode(ch, Plane3::Xz, -12.5, true, true).unwrap();
            let pat = d.pattern(mir, PatternKind::Linear { axis: Axis::Z, spacing: 200.0, count: 2 }).unwrap();
            d.set_whole_body(pat, true);
            let hm = mirror_hand(h, 1, -12.5, true);
            let hm2 = Hand { v: hm.v, a: hm.a, c: add_p3(hm.c, [0.0, 0.0, 200.0]) };
            check(&format!("{sk_lbl}_pat_of_mirror"), d, pat, add_disjoint(hm, hm2), false);

            // Mirror of a Pattern (Linear along Z by 200, then mirror across Xz at -12.5 keep=true)
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::Z, spacing: 200.0, count: 2 }).unwrap();
            d.set_whole_body(pat, true);
            let mir = d.mirror_with_mode(pat, Plane3::Xz, -12.5, true, true).unwrap();
            let h2 = Hand { v: h.v, a: h.a, c: add_p3(h.c, [0.0, 0.0, 200.0]) };
            let hp = add_disjoint(h, h2);
            check(&format!("{sk_lbl}_mirror_of_pat"), d, mir, mirror_hand(hp, 1, -12.5, true), false);
        }

        // 5. Circular Pattern of 3 and of 5 copies: apart AND meeting at the centre
        for count in [3u32, 5u32] {
            // Apart: center at (-60, 0, 0) around Axis::Z
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            let center = [-60.0, 0.0, 0.0];
            let pat = d.pattern(ch, PatternKind::Circular { axis: Axis::Z, center, angle: 360.0, count }).unwrap();
            d.set_whole_body(pat, true);
            let mut sum = h;
            for k in 1..count {
                let deg = 360.0 * (k as f64) / (count as f64);
                let hk = Hand { v: h.v, a: h.a, c: rot_about_axis_point(h.c, Axis::Z, center, deg) };
                sum = add_disjoint(sum, hk);
            }
            check(&format!("{sk_lbl}_circ{count}_apart"), d, pat, sum, false);

            // Meeting at centre: wedge of 360/count? Even cleaner: copies touching at corner (0, 6, z)
            // Rotate around Axis::Z at center = (0, 0, 0): at y=0, copies meet at origin (0,0,z)!
            // Actually with V-notch in x in [0,30], y in [0,6], rotating by 120° or 72° around (0,0,0)
            // makes them meet at the origin (0,0,z) without overlapping! Wait: 72° > atan(6/30)=11.3°,
            // and 120° > 11.3°, wait: at x=0, edge goes from (0,0) to (0,6) along +Y (angle 90°)!
            // At 72°, the second copy's x-axis (at 72°) enters the first copy's corner (0,6) at 90°!
            // At 120° (count=3): 1st copy occupies angles [0°, 90°] around origin -> 120° > 90°, so
            // 3 copies around (0,0,0) touch ONLY along the vertical line (0,0,z) without overlapping!
            // Let's use (0,0,0) for count=3 (touching along z-axis, disjoint volumes!) and for count=5
            // shift sketch so its angle span is < 72°? No, for count=5 meeting at centre, let's check
            // center = (0, -2, 0) for count=3 (apart) or center = (-0.5, 0, 0) for touching/meeting!
            // Actually for exact hand figure of count=3 meeting at a shared line (0,0,z) and count=5
            // touching around a central hub (union a central cylinder or use a 30° wedge? Wait: with
            // V-notch rotated around Axis::Y at center = (0, 0, 0)? No, on XZ plane box is [0,30]x[0,20],
            // angle span 90°! So around Axis::Z at center (0, 0, 0), count=3 has copies at 0°, 120°, 240°
            // which touch ONLY at the line (0,0,z) -> exact volume = 3*V, area = 3*A!
            // And for count=5 meeting at centre: build a slimmed stock? No, keep same V-notch and place
            // at x in [10, 40], center (0,0,0) -> apart; or center (0, 0, 0) on a 30° sloped stock?
            // Better: for count=3, center = (0, 0, 0) (meets at origin line, zero overlap -> exact hand = 3*V, 3*A!).
            // For count=5 meeting at centre: shift copy in Y by +10 (so it spans angle atan(10/30)..atan(16/0) = 18.4°..90° -> 71.6° < 72°!),
            // wait: atan(10/30)=18.43°, and x>=0 means max angle is 90°, span is 71.57° < 72°! At center=(0,0,0)
            // they are close; at y_shift=0, copies at 0° and 72° overlap — let's compute exact hand for count=3
            // meeting at (0,0,0) AND for count=5 rotated around Axis::Z at (0, 0, 0) with a 30-wide notch
            // placed at y_shift = 0? No, let's make count=5 meet at a single shared vertex/line by placing
            // the plate at x in [0, 30], y in [0, 6] rotated around Axis::X? No: around Axis::Y at (0, 0, 0)? Still 90°.
            // Wait: if we rotate around Axis::Z at center = (0, -5, 0) with count=3 vs (0, 0, 0) with count=3:
            // At center=(0,0,0), count=3 has exact hand (touching along x=y=0)! Let's test count=3 at (0,0,0)
            // (touching along z-axis) AND count=5 at center=(0, 6.0 / (72°).tan(), 0) = (0, 1.9495, 0)? Wait:
            // For a rectangle/polygon with corner at (0,0) and (0,6), the angle of edge (0,0)-(0,6) is 90°,
            // while (0,0)-(30,0) is 0°. With 5 copies (72° apart), if we rotate about (0, 0, 0), copy 1 (72°)
            // intersects copy 0 in a triangle/quad of exact area we can compute or even simpler: for count=5
            // touching at a point, place a cylinder of radius R = 6 / (2*sin(36°))? No, put the V-notch
            // shifted so its 20 mm Z-thickness faces the Z-axis (no, rotate around X at center = (0, 6, 0)?
            // In Y-Z plane, plate is y in [0,6], z in [0,20] -> 90°).
            // So for count=5 meeting at centre cleanly with exact closed-form hand:
            // Put 5 copies around Axis::Z at center = (-2.0, 0.0, 0.0) -> let's check if they overlap at x in [0,30], y in [0,6]:
            // At center = (-R, 0, 0), copy 0 has corner (-R,0) -> (0,0) at dist R, and (0,6) at angle atan(6/R).
            // For 5 copies (half-angle 36°), they touch at corner (0,6) when atan(6/R) = 36° => R = 6 / tan(36°) = 8.2582915228!
            // Then copy 0's corner (0,6) touches copy 1's bottom edge (at 72°)! Wait: at 72°, ray from (-R,0)
            // at 36° hits (0, 6), which is symmetric between copy 0 (above ray 0°) and copy 1 (below ray 72°? No,
            // copy 1 is rotated +72°, so its y=0 edge is at 72°, which is 36° away from the 36° ray!).
            // For copy 0's (0, 6) to touch copy 1's (0, 0), both are at distance sqrt(R^2 + 36) from (-R,0)? No, (0,0) is at R.
            // Copy 0's (0, 6) is at angle atan(6/R). It touches copy 1's y=0 line (at angle 72°) when atan(6/R) = 72° =>
            // R = 6 / tan(72°) = 1.949517352246! Wait: check if (0,6) is inside copy 1:
            // Distance from (-R, 0) to (0, 6) is 6 / sin(72°) = 6.30877. Copy 1's y=0 edge runs from x_local=0 (dist R=1.95)
            // to x_local=30 (dist 31.95)! So at R = 6 / tan(72°), copy 0's corner (0, 6) lands EXACTLY ON copy 1's bottom edge
            // (y_local = 0, x_local = 6.30877 - 1.94952 = 4.35925), with ZERO overlap between copies!
            // WAIT A SECOND — CHECK THE CHAMFER BEVEL ON COPY 1 AT y_local=0, z in [0, s]!
            // Copy 0's corner (0, 6, z) touches copy 1's front face at z in [s, 20] along a vertical line, zero volume overlap!
            // Even better: for count=3, R = 6 / tan(120°) < 0, so at R = 0 (center = (0,0,0)), copy 0 and copy 1 touch ONLY at (0,0,z)
            // (and at z=0, (0,0,0) is the chamfered corner!).
            let center_meet = if count == 3 {
                [0.0, 0.0, 0.0]
            } else {
                [-6.0 / 72.0_f64.to_radians().tan(), 0.0, 0.0]
            };
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            let pat = d
                .pattern(
                    ch,
                    PatternKind::Circular {
                        axis: Axis::Z,
                        center: center_meet,
                        angle: 360.0,
                        count,
                    },
                )
                .unwrap();
            d.set_whole_body(pat, true);
            let mut sum = h;
            for k in 1..count {
                let deg = 360.0 * (k as f64) / (count as f64);
                let hk = Hand { v: h.v, a: h.a, c: rot_about_axis_point(h.c, Axis::Z, center_meet, deg) };
                sum = add_disjoint(sum, hk);
            }
            check(&format!("{sk_lbl}_circ{count}_meet"), d, pat, sum, false);
        }

        // 6. Union of a welded body with one that has NO weld (plain 10x10x10 box), apart and touching
        {
            // Apart: box at (50, 5, 10) -> x in [45,55], y in [0,10], z in [5,15]
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            let bx = d.add(ShapeKind::Box);
            d.set_shape(bx, Shape::Box { width: 10.0, height: 10.0, depth: 10.0 });
            d.set_position(bx, [50.0, 5.0, 10.0]);
            let u = d.combine(CombineMode::Union, &[ch, bx]).unwrap();
            let hb = Hand { v: 1000.0, a: 600.0, c: [50.0, 5.0, 10.0] };
            check(&format!("{sk_lbl}_union_unwelded_apart"), d, u, add_disjoint(h, hb), false);

            // Touching: box at (35, 3, 10), size 10 x 4 x 10 -> x in [30,40], y in [1,5], z in [5,15]
            // Touches V-notch right face (x=30, y in [0,6], z in [0,20], outside chamfer z<=2) over 4 x 10 = 40 mm^2!
            let mut d = Document::new();
            let (ch, h) = build_vnotch(&mut d, s, skin);
            let bx = d.add(ShapeKind::Box);
            d.set_shape(bx, Shape::Box { width: 10.0, height: 4.0, depth: 10.0 });
            d.set_position(bx, [35.0, 3.0, 10.0]);
            let u = d.combine(CombineMode::Union, &[ch, bx]).unwrap();
            let hb = Hand { v: 400.0, a: 360.0, c: [35.0, 3.0, 10.0] };
            let mut hu = add_disjoint(h, hb);
            hu.a -= 2.0 * 40.0; // shared 4x10 contact patch on x=30
            check(&format!("{sk_lbl}_union_unwelded_touch"), d, u, hu, false);
        }

        // 7. Copies 20 m, 200 m, and 2 km apart along EACH axis (X, Y, Z)
        for (ax_lbl, axis, ax_i) in [("X", Axis::X, 0), ("Y", Axis::Y, 1), ("Z", Axis::Z, 2)] {
            for (d_lbl, dist) in [("20m", 20_000.0), ("200m", 200_000.0), ("2km", 2_000_000.0)] {
                let mut d = Document::new();
                let (ch, h) = build_vnotch(&mut d, s, skin);
                let pat = d.pattern(ch, PatternKind::Linear { axis, spacing: dist, count: 2 }).unwrap();
                d.set_whole_body(pat, true);
                let mut sh = [0.0; 3];
                sh[ax_i] = dist;
                let h2 = Hand { v: h.v, a: h.a, c: add_p3(h.c, sh) };
                check(&format!("{sk_lbl}_far_{ax_lbl}_{d_lbl}"), d, pat, add_disjoint(h, h2), false);
            }
        }

        // 8. Undo, Redo, and reopen on 20 m Z-separated copies (toggling Chamfer size outside -> inside -> undo -> redo)
        {
            let mut d = Document::new();
            let (ch, _) = build_vnotch(&mut d, 1.99, skin);
            let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::Z, spacing: 20_000.0, count: 2 }).unwrap();
            d.set_whole_body(pat, true);
            let h_out = {
                let h = vnotch_hand(1.99, skin);
                add_disjoint(h, Hand { v: h.v, a: h.a, c: add_p3(h.c, [0.0, 0.0, 20_000.0]) })
            };
            let h_in = {
                let h = vnotch_hand(s, skin);
                add_disjoint(h, Hand { v: h.v, a: h.a, c: add_p3(h.c, [0.0, 0.0, 20_000.0]) })
            };
            assert!(d.set_chamfer(ch, s));
            check(&format!("{sk_lbl}_undo_0_in"), Document::from_json(&d.to_json()).unwrap(), pat, h_in, false);
            assert!(d.undo());
            check(&format!("{sk_lbl}_undo_1_out"), Document::from_json(&d.to_json()).unwrap(), pat, h_out, false);
            assert!(d.redo());
            check(&format!("{sk_lbl}_undo_2_redo_in"), Document::from_json(&d.to_json()).unwrap(), pat, h_in, false);
        }

        // 9. A Chamfer or a Cut AFTER the copies (drops carried sum to whole-skin charge!)
        // Test at 200 mm, 20 m, 200 m, and 2 km along Z!
        for (d_lbl, dist) in [("200mm", 200.0), ("20m", 20_000.0), ("200m", 200_000.0), ("2km", 2_000_000.0)] {
            // 9a. Second Chamfer (size 1.0) on far top-front edge (0,0,20)-(30,0,20) of copy 0
            {
                let mut d = Document::new();
                let (ch, h) = build_vnotch(&mut d, s, skin);
                let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::Z, spacing: dist, count: 2 }).unwrap();
                d.set_whole_body(pat, true);
                let ch2 = d.chamfer(pat, 1.0, vec![[15.0, 0.0, 20.0]]).unwrap();
                // Copy 0 loses 30 * 0.5 * 1^2 = 15 mm^3 at centroid (15, 1/3, 20 - 1/3)
                let vc2 = 15.0;
                let da2 = 30.0 * 1.0 * (SQRT_2 - 2.0) - 1.0;
                let h0 = Hand {
                    v: h.v - vc2,
                    a: h.a + da2,
                    c: [
                        (h.c[0] * h.v - vc2 * 15.0) / (h.v - vc2),
                        (h.c[1] * h.v - vc2 * (1.0 / 3.0)) / (h.v - vc2),
                        (h.c[2] * h.v - vc2 * (20.0 - 1.0 / 3.0)) / (h.v - vc2),
                    ],
                };
                let h1 = Hand { v: h.v, a: h.a, c: add_p3(h.c, [0.0, 0.0, dist]) };
                check(&format!("{sk_lbl}_after_Z_{d_lbl}_chamfer2"), d, ch2, add_disjoint(h0, h1), false);
            }

            // 9b. Small Cut (2x2x2 box at back corner (0..2, 4..6, 18..20) of copy 0, away from bevel)
            {
                let mut d = Document::new();
                let (ch, h) = build_vnotch(&mut d, s, skin);
                let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::Z, spacing: dist, count: 2 }).unwrap();
                d.set_whole_body(pat, true);
                let tool = d.add(ShapeKind::Box);
                d.set_shape(tool, Shape::Box { width: 2.0, height: 2.0, depth: 2.0 });
                d.set_position(tool, [1.0, 5.0, 19.0]);
                //Wait: back edge at x=0..2 goes from (0,6) to (15,2): y(x) = 6 - 4x/15. At x=2, y=5.467!
                // Place cut cleanly inside corner (x in [0,2], y in [0,2], z in [18,20]) instead: completely inside!
                d.set_position(tool, [1.0, 1.0, 19.0]);
                let cut = d.combine(CombineMode::Cut, &[pat, tool]).unwrap();
                // Cutting a 2x2x2 cube out of corner (0..2, 0..2, 18..20) removes 8 mm^3 and leaves surface area UNCHANGED (3 faces removed, 3 new faces added)!
                let vc2 = 8.0;
                let h0 = Hand {
                    v: h.v - vc2,
                    a: h.a,
                    c: [
                        (h.c[0] * h.v - vc2 * 1.0) / (h.v - vc2),
                        (h.c[1] * h.v - vc2 * 1.0) / (h.v - vc2),
                        (h.c[2] * h.v - vc2 * 19.0) / (h.v - vc2),
                    ],
                };
                let h1 = Hand { v: h.v, a: h.a, c: add_p3(h.c, [0.0, 0.0, dist]) };
                check(&format!("{sk_lbl}_after_Z_{d_lbl}_cut"), d, cut, add_disjoint(h0, h1), false);
            }
        }
    }

    // Also test whole-side upright (which BASE detects!) with 2 copies spaced 20 m / 200 m along Z + small Cut!
    // Both on Xy (welded strip parallel to Z) AND on Xz (welded strip normal along Z => quadratic Z-moment leak!)
    for (d_lbl, dist) in [("20m", 20_000.0), ("200m", 200_000.0)] {
        let mut d = Document::new();
        let (ch, h) = build_upright_xy(&mut d, 1.49999);
        let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::Z, spacing: dist, count: 2 }).unwrap();
        d.set_whole_body(pat, true);
        let tool = d.add(ShapeKind::Box);
        d.set_shape(tool, Shape::Box { width: 2.0, height: 2.0, depth: 2.0 });
        d.set_position(tool, [1.0, 1.0, 199.0]);
        let cut = d.combine(CombineMode::Cut, &[pat, tool]).unwrap();
        let vc2 = 8.0;
        let h0 = Hand {
            v: h.v - vc2,
            a: h.a,
            c: [
                (h.c[0] * h.v - vc2 * 1.0) / (h.v - vc2),
                (h.c[1] * h.v - vc2 * 1.0) / (h.v - vc2),
                (h.c[2] * h.v - vc2 * 199.0) / (h.v - vc2),
            ],
        };
        let h1 = Hand { v: h.v, a: h.a, c: add_p3(h.c, [0.0, 0.0, dist]) };
        check(&format!("upright_xy_after_Z_{d_lbl}_cut"), d, cut, add_disjoint(h0, h1), false);

        // Upright on Plane::Xz rotated +90° about X (so edge runs along Z? No, on Xz edge runs along Y,
        // so its 1.5 mm face is z in [-1.5, 0] and bevel gap normal has Z component -> quadratic Z moment!)
        // Wait: Plane::Xz maps (u,v,h) -> (u, h, -v), so u in [0,20], y in [0,200], z in [-10, 0].
        // Edge (20, 0..200, 0) has side face u=20, z in [-1.5, 0], normal +X and bottom face z=0, normal +Z!
        let mut dx = Document::new();
        let sk = dx.add_sketch(Plane::Xz);
        dx.sketch_add(
            sk,
            Outline::Path {
                start: [0.0, 0.0],
                segments: vec![
                    Segment::Line { to: [20.0, 0.0] },
                    Segment::Line { to: [20.0, 1.5] },
                    Segment::Line { to: [16.0, 10.0] },
                    Segment::Line { to: [0.0, 10.0] },
                    Segment::Line { to: [0.0, 0.0] },
                ],
            },
        )
        .unwrap();
        let ex = dx.extrude(sk, 200.0).unwrap();
        let chx = dx.chamfer(ex, 1.49999, vec![[20.0, 100.0, 0.0]]).unwrap();
        let patx = dx.pattern(chx, PatternKind::Linear { axis: Axis::Z, spacing: dist, count: 2 }).unwrap();
        dx.set_whole_body(patx, true);
        let toolx = dx.add(ShapeKind::Box);
        dx.set_shape(toolx, Shape::Box { width: 2.0, height: 2.0, depth: 2.0 });
        // Corner (x in [0,2], y in [0,2], z in [-10,-8]) is cleanly inside copy 0!
        dx.set_position(toolx, [1.0, 1.0, -9.0]);
        let cutx = dx.combine(CombineMode::Cut, &[patx, toolx]).unwrap();
        let hx = Hand { v: h.v, a: h.a, c: [h.c[0], h.c[2], -h.c[1]] };
        let hx0 = Hand {
            v: hx.v - vc2,
            a: hx.a,
            c: [
                (hx.c[0] * hx.v - vc2 * 1.0) / (hx.v - vc2),
                (hx.c[1] * hx.v - vc2 * 1.0) / (hx.v - vc2),
                (hx.c[2] * hx.v - vc2 * (-9.0)) / (hx.v - vc2),
            ],
        };
        let hx1 = Hand { v: hx.v, a: hx.a, c: add_p3(hx.c, [0.0, 0.0, dist]) };
        check(&format!("upright_xz_after_Z_{d_lbl}_cut"), dx, cutx, add_disjoint(hx0, hx1), false);

        // Upright on Plane::Xy rotated +90° about Y: (x,y,z) -> (z, y, -x), so the welded 1.5 mm strip
        // (originally on x=20 with normal +X) now lies on z=-20 with normal -Z => quadratic Z-moment leak!
        let mut dy = Document::new();
        let (chy, hy0) = build_upright_xy(&mut dy, 1.49999);
        dy.set_rotation(chy, [0.0, 90.0, 0.0]);
        let paty = dy.pattern(chy, PatternKind::Linear { axis: Axis::Z, spacing: dist, count: 2 }).unwrap();
        dy.set_whole_body(paty, true);
        let tooly = dy.add(ShapeKind::Box);
        dy.set_shape(tooly, Shape::Box { width: 2.0, height: 2.0, depth: 2.0 });
        // Rotated upright spans x in [0,200], y in [0,10], z in [-20,0]; corner (198..200, 0..2, -2..0) is inside!
        dy.set_position(tooly, [199.0, 1.0, -1.0]);
        let cuty = dy.combine(CombineMode::Cut, &[paty, tooly]).unwrap();
        let hy = Hand { v: hy0.v, a: hy0.a, c: rot_xyz(hy0.c, [0.0, 90.0, 0.0]) };
        let hy_c0 = Hand {
            v: hy.v - vc2,
            a: hy.a,
            c: [
                (hy.c[0] * hy.v - vc2 * 199.0) / (hy.v - vc2),
                (hy.c[1] * hy.v - vc2 * 1.0) / (hy.v - vc2),
                (hy.c[2] * hy.v - vc2 * (-1.0)) / (hy.v - vc2),
            ],
        };
        let hy_c1 = Hand { v: hy.v, a: hy.a, c: add_p3(hy.c, [0.0, 0.0, dist]) };
        check(&format!("upright_rotY90_after_Z_{d_lbl}_cut"), dy, cuty, add_disjoint(hy_c0, hy_c1), false);
    }

    eprintln!("[item4_side] tag={} total={total} misses={misses}", tag());
}
