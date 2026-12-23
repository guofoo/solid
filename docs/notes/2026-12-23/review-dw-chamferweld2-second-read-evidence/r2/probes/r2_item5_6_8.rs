//! Review DW Round 2: Items 5 (join), 6 (lost copy), and 8 (50 ordinary + 237 tracked).
use solid_engine::{FacePick, Mesh, MeshEngine, Outline, P3, Plane, Plane3, Segment, Solid, shown_step};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::{PI, SQRT_2};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

fn built(solid: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "r2-trial".into())
}

fn tables_dir() -> String {
    "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/r2/tables".into()
}

fn chamfer_at(d: &mut Document, target: ItemId, size: f64, p: P3) -> ItemId {
    let m = built(&d.tagged_solid_of(target).unwrap()).unwrap();
    let ix = m.edge_at(p).expect("edge_at");
    let ch = d.chamfer(target, size, vec![p]).unwrap();
    d.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
    ch
}

// ArcDip stock scaled by k: (0,0)-(30k,0)-(30k,6k), arc through (15k,2k) to (0,6k), height 20k.
// Radius R = 241/8 * k = 30.125 * k, center (15k, 2k + R).
// Exact section area, perimeter, and centroid of the unchamfered stock, plus chamfer cut at Size s.
fn arcdip_stock_metrics(k: f64) -> (f64, f64, f64) {
    // 2D area S0, perimeter P0, centroid y_c0 (x_c0 = 15k)
    let r = (241.0 / 8.0) * k;
    let half_w = 15.0 * k;
    let half_ang = (half_w / r).asin();
    let seg_area = r * r * half_ang - half_w * (r - 4.0 * k);
    let s0 = 180.0 * k * k - seg_area;
    let arc_len = 2.0 * r * half_ang;
    let p0 = 30.0 * k + 12.0 * k + arc_len;
    // Centroid y of circular segment below chord y=6k (center at cy = 2k + r):
    // Segment is symmetrical about x=15k, distance from circle center to segment centroid is
    // d_seg = 4*r*sin^3(half_ang) / (3*(2*half_ang - sin(2*half_ang)))
    let a = 2.0 * half_ang;
    let d_seg = 4.0 * r * half_ang.sin().powi(3) / (3.0 * (a - a.sin()));
    let y_seg = (2.0 * k + r) - d_seg;
    let y_c0 = (180.0 * k * k * (3.0 * k) - seg_area * y_seg) / s0;
    (s0, p0, y_c0)
}

fn arcdip_chamfer_hand(k: f64, s: f64) -> (f64, f64, P3, f64, f64) {
    // Returns (V, A, C, S0, P0) for single chamfered ArcDip of scale k, chamfer size s <= 2k
    // For s > 2k (dip into arc), integrate numerically with 512 strips (exact to 1e-12)
    let (s0, p0, y_c0) = arcdip_stock_metrics(k);
    let h = 20.0 * k;
    let v0 = s0 * h;
    let a0 = 2.0 * s0 + p0 * h;
    let mut v_cut = 30.0 * k * 0.5 * s * s;
    let mut my_cut = v_cut * (s / 3.0);
    let mut mz_cut = v_cut * (s / 3.0);
    let mut da = 30.0 * k * s * (SQRT_2 - 2.0) - s * s;
    let gap = s - 2.0 * k;
    if gap > 0.0 {
        let r = (241.0 / 8.0) * k;
        let half = (1.0 - gap / r).acos();
        let n = 512usize;
        for i in 0..n {
            let t = half * (i as f64 + 0.5) / (n as f64);
            let dt = half / (n as f64);
            let dy = r * t.sin() * dt;
            let y = 2.0 * k + r * (1.0 - t.cos());
            let strip = 2.0 * r * t.sin() * dy;
            let dv = strip * (s - y);
            v_cut -= dv;
            my_cut -= dv * y;
            mz_cut -= dv * (s - y) / 2.0;
            da -= (SQRT_2 - 1.0) * strip + 2.0 * r * (s - y) * dt;
        }
    }
    let v = v0 - v_cut;
    let a = a0 + da;
    let c = [
        15.0 * k,
        (v0 * y_c0 - my_cut) / v,
        (v0 * (h / 2.0) - mz_cut) / v,
    ];
    (v, a, c, s0, p0)
}

fn build_arcdip(d: &mut Document, k: f64, s: f64) -> ItemId {
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [0.0, 0.0],
            segments: vec![
                Segment::Line { to: [30.0 * k, 0.0] },
                Segment::Line { to: [30.0 * k, 6.0 * k] },
                Segment::Arc {
                    through: [15.0 * k, 2.0 * k],
                    to: [0.0, 6.0 * k],
                },
                Segment::Line { to: [0.0, 0.0] },
            ],
        },
    )
    .unwrap();
    let ex = d.extrude(sk, 20.0 * k).unwrap();
    chamfer_at(d, ex, s, [15.0 * k, 0.0, 0.0])
}

#[test]
fn item5_join() {
    let path = format!("{}/{}-item5-join.tsv", tables_dir(), tag());
    let mut f = std::fs::File::create(&path).unwrap();
    writeln!(
        f,
        "case\tscale\tgap\tdz\troute\tv_raw\tv_err\tv_step\tv_hand\tv_ok\ta_raw\ta_err\ta_step\ta_hand\ta_ok\tc_miss\tc_err\tc_ok\treason"
    )
    .unwrap();

    let mut total = 0usize;
    let mut misses = 0usize;

    // 1. Engineer's ArcDip join at scales 1, 100, 1000, with chamfer gap in {-1e-5, -4.5e-5, +1e-5}
    //    and touching faces dz in {0, +1e-5, +1e-4, -1e-5, -1e-4} (and scaled dz for k>1)
    for &k in &[1.0_f64, 100.0, 1000.0] {
        let h = 20.0 * k;
        for &gap in &[-1e-5_f64, -4.5e-5, 1e-5] {
            let s = 2.0 * k + gap;
            let (v1, a1, c1, s0, p0) = arcdip_chamfer_hand(k, s);
            let mut dz_list = vec![0.0, 1e-5, 1e-4, -1e-5, -1e-4];
            if k > 1.0 {
                dz_list.push(1e-5 * k);
                dz_list.push(-1e-5 * k);
            }
            for dz in dz_list {
                let mut d = Document::new();
                let id1 = build_arcdip(&mut d, k, s);
                let id2 = d.duplicate(&[id1])[0];
                d.set_position(id2, [0.0, 0.0, h + dz]);
                let root = d.combine(CombineMode::Union, &[id1, id2]).unwrap();

                // Hand figure for union of copy1 ([0,h], bevel at z=0) and copy2 ([h+dz, 2h+dz], bevel at z=h+dz):
                // - dz > 0 (apart): V = 2*v1, A = 2*a1, C = [c1[0], c1[1], c1[2] + (h+dz)/2]
                // - dz == 0 (touching on z=h): copy1 top is S0; copy2 bottom is S0 - (30k*s - extra_dip_area)
                //   For gap <= 0, copy2 bottom is S0 - 30k*s (strictly inside S0), so shared contact area = S0 - 30k*s!
                // - dz < 0 (overlap eps = -dz < s): copy1 completely fills z in [h-eps, h] with section S0,
                //   so copy2's portion in [h-eps, h] is absorbed into copy1!
                let (v_hand, a_hand, c_hand) = if dz > 0.0 {
                    (2.0 * v1, 2.0 * a1, [c1[0], c1[1], c1[2] + (h + dz) / 2.0])
                } else if dz == 0.0 {
                    let dip_area = if gap > 0.0 {
                        let r = (241.0 / 8.0) * k;
                        let half = (1.0 - gap / r).acos();
                        r * r * (half - half.sin() * half.cos())
                    } else {
                        0.0
                    };
                    let shared = s0 - (30.0 * k * s - dip_area);
                    (2.0 * v1, 2.0 * (a1 - shared), [c1[0], c1[1], c1[2] + h / 2.0])
                } else {
                    let eps = -dz;
                    // For gap <= 0 and eps < s:
                    // Volume removed from overlap: copy2's solid inside z' in [0, eps] is S0*eps - 30k*(s*eps - 0.5*eps^2)
                    // (For gap > 0 and eps <= 1e-4*k, eps << s, we still subtract the tiny dip slice if any)
                    let (_, _, y_c0) = arcdip_stock_metrics(k);
                    let bevel_slice_v = 30.0 * k * (s * eps - 0.5 * eps * eps);
                    let overlap_v = s0 * eps - bevel_slice_v;
                    let v_tot = 2.0 * v1 - overlap_v;
                    // Overlap centroid in z is h - eps/2 (approx to 1e-9 for tiny eps; exact for bevel slice):
                    let my_bs = 30.0 * k * (0.5 * s * s * eps - 0.5 * s * eps * eps + eps.powi(3) / 6.0);
                    let mz_bs = 30.0 * k * (0.5 * s * eps * eps - eps.powi(3) / 3.0);
                    let my_ov = s0 * eps * y_c0 - my_bs;
                    let mz_ov = s0 * eps * (h - eps / 2.0) - (bevel_slice_v * (h - eps) + mz_bs);
                    let my_tot = 2.0 * v1 * c1[1] - my_ov;
                    let mz_tot = v1 * c1[2] + v1 * (c1[2] + h - eps) - mz_ov;
                    // Area change vs 2*a1:
                    // - copy2 bottom (S0 - 30k*s) vanishes inside copy1
                    // - copy1 top (S0) loses the area of copy2's section at z'=eps (S0 - 30k*(s - eps))
                    // - copy2 vertical walls of height eps vanish: (p0 - 30k)*eps - 2*(s*eps - 0.5*eps^2) [on sides]
                    //   WAIT: copy2 front wall y=0 only exists for z' >= s, so NO front wall in [0, eps]!
                    //   Side walls x=0 and x=30k in [0, eps] span y in [s - z', 6k], total area 2*(6k*eps - (s*eps - 0.5*eps^2))
                    //   Back arc wall spans full height eps: arc_len * eps
                    //   Copy2 bevel face in [0, eps] vanishes: 30k * eps * SQRT_2!
                    let arc_len = p0 - 42.0 * k;
                    let lost_wall = arc_len * eps + 2.0 * (6.0 * k * eps - (s * eps - 0.5 * eps * eps));
                    let lost_bevel = 30.0 * k * eps * SQRT_2;
                    let lost_caps = (s0 - 30.0 * k * s) + (s0 - 30.0 * k * (s - eps));
                    let a_tot = 2.0 * a1 - lost_caps - lost_wall - lost_bevel;
                    (v_tot, a_tot, [15.0 * k, my_tot / v_tot, mz_tot / v_tot])
                };

                total += 1;
                let cname = format!("arcdip_k{k}_g{gap:+.1e}_dz{dz:+.1e}");
                match built(&d.tagged_solid_of(root).unwrap()) {
                    Ok(m) => {
                        let route = if m.exact { "exact" } else { "about" };
                        let v = m.shown_volume(0.0);
                        let a = m.shown_area(0.0);
                        let (c, dc) = m.shown_centre(0.0);
                        let cm = (0..3).map(|i| (c[i] - c_hand[i]).abs()).fold(0.0_f64, f64::max);
                        let vok = (v.value - v_hand).abs() <= v.error;
                        let aok = (a.value - a_hand).abs() <= a.error;
                        let cok = cm <= dc;
                        let reason = m.approximation_reason().unwrap_or("-");
                        writeln!(
                            f,
                            "{cname}\t{k}\t{gap}\t{dz}\t{route}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{vok}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{aok}\t{:.12e}\t{:.12e}\t{cok}\t{reason}",
                            v.value, v.error, shown_step(v.error), v_hand,
                            a.value, a.error, shown_step(a.error), a_hand,
                            cm, dc
                        )
                        .unwrap();
                        if !(vok && aok && cok) {
                            misses += 1;
                            eprintln!(
                                "  MISS [{}] {cname} ({route}): v={:.6}±{:.3e} hand={:.6} ({vok}) | a={:.6}±{:.3e} hand={:.6} ({aok}) | cm={:.3e}±{:.3e} ({cok})",
                                tag(), v.value, v.error, v_hand, a.value, a.error, a_hand, cm, dc
                            );
                        }
                    }
                    Err(e) => {
                        writeln!(f, "{cname}\t{k}\t{gap}\t{dz}\trefused\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t{}", v_hand, a_hand, e.message.replace('\t', " ")).unwrap();
                    }
                }
            }
        }
    }

    // 2. Also test oblique (15°) slanted rail meeting at a touching join at scale 1, 100, 1000!
    //    (Where slide = gap / sin(15°) can exceed edge.tolerance + body.tolerance!)
    for &k in &[1.0_f64, 100.0, 1000.0] {
        let h = 20.0 * k;
        let a_rad = 15.0_f64.to_radians();
        let x3 = (2.0 * k) / a_rad.tan();
        let pts = [[0.0, 0.0], [30.0 * k, 0.0], [30.0 * k, 6.0 * k], [x3, 2.0 * k]];
        for &gap in &[-4.5e-5_f64, -3e-5, -1e-5] {
            let s = 2.0 * k + gap;
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: pts[0],
                    segments: vec![
                        Segment::Line { to: pts[1] },
                        Segment::Line { to: pts[2] },
                        Segment::Line { to: pts[3] },
                        Segment::Line { to: pts[0] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, h).unwrap();
            let id1 = chamfer_at(&mut d, ex, s, [15.0 * k, 0.0, 0.0]);
            let id2 = d.duplicate(&[id1])[0];
            d.set_position(id2, [0.0, 0.0, h]);
            let root = d.combine(CombineMode::Union, &[id1, id2]).unwrap();

            // Hand figure for polygon + chamfer along (0,0)-(30k,0) at s <= 2k:
            // Section polygon: (0,0)-(30k,0)-(30k,6k)-(x3,2k)
            let mut s0 = 0.0;
            let mut mx0 = 0.0;
            let mut my0 = 0.0;
            let mut p0 = 0.0;
            for i in 0..4 {
                let [x0, y0] = pts[i];
                let [x1, y1] = pts[(i + 1) % 4];
                let cr = x0 * y1 - x1 * y0;
                s0 += cr;
                mx0 += (x0 + x1) * cr;
                my0 += (y0 + y1) * cr;
                p0 += (x1 - x0).hypot(y1 - y0);
            }
            s0 *= 0.5;
            mx0 /= 6.0;
            my0 /= 6.0;
            // Chamfer cut: y in [0, s], z in [0, s - y], x in [y * cot(15°), 30k]
            let cot = 1.0 / a_rad.tan();
            let v_cut = 30.0 * k * 0.5 * s * s - cot * s.powi(3) / 6.0;
            let mx_cut = 0.5 * (30.0 * k).powi(2) * 0.5 * s * s - cot * cot * s.powi(4) / 24.0;
            let my_cut = 30.0 * k * s.powi(3) / 6.0 - cot * s.powi(4) / 12.0;
            let mz_cut = 30.0 * k * s.powi(3) / 6.0 - cot * s.powi(4) / 24.0;
            let cut_xy = 30.0 * k * s - 0.5 * cot * s * s;
            let da = -cut_xy - 30.0 * k * s - 0.5 * s * s - (1.0 / a_rad.sin()) * 0.5 * s * s + SQRT_2 * cut_xy;
            let v1 = s0 * h - v_cut;
            let a1 = 2.0 * s0 + p0 * h + da;
            let c1 = [
                (mx0 * h - mx_cut) / v1,
                (my0 * h - my_cut) / v1,
                (s0 * h * h / 2.0 - mz_cut) / v1,
            ];
            let shared = s0 - cut_xy;
            let v_hand = 2.0 * v1;
            let a_hand = 2.0 * (a1 - shared);
            let c_hand = [c1[0], c1[1], c1[2] + h / 2.0];

            total += 1;
            let cname = format!("oblique15_join_k{k}_g{gap:+.1e}");
            match built(&d.tagged_solid_of(root).unwrap()) {
                Ok(m) => {
                    let route = if m.exact { "exact" } else { "about" };
                    let v = m.shown_volume(0.0);
                    let a = m.shown_area(0.0);
                    let (c, dc) = m.shown_centre(0.0);
                    let cm = (0..3).map(|i| (c[i] - c_hand[i]).abs()).fold(0.0_f64, f64::max);
                    let vok = (v.value - v_hand).abs() <= v.error;
                    let aok = (a.value - a_hand).abs() <= a.error;
                    let cok = cm <= dc;
                    let reason = m.approximation_reason().unwrap_or("-");
                    writeln!(
                        f,
                        "{cname}\t{k}\t{gap}\t0\t{route}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{vok}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{aok}\t{:.12e}\t{:.12e}\t{cok}\t{reason}",
                        v.value, v.error, shown_step(v.error), v_hand,
                        a.value, a.error, shown_step(a.error), a_hand,
                        cm, dc
                    )
                    .unwrap();
                    if !(vok && aok && cok) {
                        misses += 1;
                        eprintln!(
                            "  MISS [{}] {cname} ({route}): v={:.6}±{:.3e} hand={:.6} ({vok}) | a={:.6}±{:.3e} hand={:.6} ({aok}) | cm={:.3e}±{:.3e} ({cok})",
                            tag(), v.value, v.error, v_hand, a.value, a.error, a_hand, cm, dc
                        );
                    }
                }
                Err(e) => {
                    writeln!(f, "{cname}\t{k}\t{gap}\t0\trefused\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t{}", v_hand, a_hand, e.message.replace('\t', " ")).unwrap();
                }
            }
        }
    }

    eprintln!("[item5_join] tag={} total={total} misses={misses}", tag());
}

#[test]
fn item6_lost_copy() {
    let path = format!("{}/{}-item6-lost.tsv", tables_dir(), tag());
    let mut f = std::fs::File::create(&path).unwrap();
    writeln!(
        f,
        "case\troute\tverts\tv_raw\tv_err\tv_step\tv_hand\tv_ok\ta_raw\ta_err\ta_step\ta_hand\ta_ok\tcx\tcy\tcz\tc_err\tc_miss\tc_ok\treason"
    )
    .unwrap();

    // Engineer's 4 lost-copy documents from r4/lost.tsv:
    // Plane::Yz, V-notch (30x6x20, tip at (15,2)), s=1.999955, skin in [false, true],
    // rotated 37° about Z, copied 20,000 mm along X via pattern and union.
    let s = 1.999955_f64;
    let pts = [[30.0, 0.0], [30.0, 6.0], [15.0, 2.0], [0.0, 6.0], [0.0, 0.0]];
    let frame_yz = |[x, y, z]: P3| [z, y, -x];
    let rot_z37 = |[x, y, z]: P3| {
        let (sn, cs) = 37.0_f64.to_radians().sin_cos();
        [x * cs - y * sn, x * sn + y * cs, z]
    };

    for skin in [false, true] {
        for mode in ["pattern", "union"] {
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Yz);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0.0, 0.0],
                    segments: pts.iter().map(|&to| Segment::Line { to }).collect(),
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
                        point: frame_yz([4.0, 3.5, 20.0]),
                        normal: frame_yz([0.0, 0.0, 1.0]),
                    },
                )
                .unwrap()
            } else {
                ex
            };
            let id = d.chamfer(base, s, vec![frame_yz([15.0, 0.0, 0.0])]).unwrap();
            d.set_rotation(id, [0.0, 0.0, 37.0]);
            let root = if mode == "pattern" {
                let pat = d
                    .pattern(
                        id,
                        PatternKind::Linear {
                            axis: Axis::X,
                            spacing: 20_000.0,
                            count: 2,
                        },
                    )
                    .unwrap();
                d.set_whole_body(pat, true);
                pat
            } else {
                let other = d.duplicate(&[id])[0];
                d.set_rotation(other, [0.0, 0.0, 37.0]);
                d.set_position(other, [20_000.0, 0.0, 0.0]);
                d.combine(CombineMode::Union, &[id, other]).unwrap()
            };

            // Save first case for hidden window inspection!
            if !skin && mode == "pattern" && tag() == "r2-trial" {
                let save_path = PathBuf::from(
                    "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/r2/windows/lost_copy.solid.unchecked",
                );
                let _ = d.save(&save_path);
            }

            // Hand figure for two copies:
            let mut v1 = 2400.0 - 15.0 * s * s;
            let mut a1 = 2.0 * 120.0 + (30.0 + 12.0 + 2.0 * 15.0_f64.hypot(4.0)) * 20.0
                + (30.0 * s * (SQRT_2 - 2.0) - s * s);
            let mut mx1 = 2400.0 * 15.0 - 15.0 * s * s * 15.0;
            let mut my1 = (180.0 * 3.0 - 60.0 * (14.0 / 3.0)) * 20.0 - 15.0 * s * s * (s / 3.0);
            let mut mz1 = 2400.0 * 10.0 - 15.0 * s * s * (s / 3.0);
            if skin {
                let vh = PI * 0.25 * 20.0;
                v1 -= vh;
                a1 += PI * (20.0 - 0.5);
                mx1 -= vh * 4.0;
                my1 -= vh * 3.5;
                mz1 -= vh * 10.0;
            }
            let c1 = rot_z37(frame_yz([mx1 / v1, my1 / v1, mz1 / v1]));
            let v_hand = 2.0 * v1;
            let a_hand = 2.0 * a1;
            let c_hand = [c1[0] + 10_000.0, c1[1], c1[2]];

            let cname = format!("Yz_V_skin{skin}_rotZ37_20m_{mode}");
            let m = built(&d.tagged_solid_of(root).unwrap()).unwrap();
            let route = if m.exact { "exact" } else { "about" };
            let v = m.shown_volume(0.0);
            let a = m.shown_area(0.0);
            let (c, dc) = m.shown_centre(0.0);
            let cm = (0..3).map(|i| (c[i] - c_hand[i]).abs()).fold(0.0_f64, f64::max);
            let vok = (v.value - v_hand).abs() <= v.error;
            let aok = (a.value - a_hand).abs() <= a.error;
            let cok = cm <= dc;
            let reason = m.approximation_reason().unwrap_or("-");
            writeln!(
                f,
                "{cname}\t{route}\t{}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{vok}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{aok}\t{:.9}\t{:.9}\t{:.9}\t{:.12e}\t{:.12e}\t{cok}\t{reason}",
                m.positions.len(),
                v.value, v.error, shown_step(v.error), v_hand,
                a.value, a.error, shown_step(a.error), a_hand,
                c[0], c[1], c[2], dc, cm
            )
            .unwrap();
            eprintln!(
                "[{}] {cname}: {route} verts={} v={:.3}±{:.3} (step {}) hand={:.3} vok={vok} | a={:.3}±{:.3} (step {}) | c=({:.3},{:.3},{:.3})±{:.3} cok={cok}",
                tag(), m.positions.len(), v.value, v.error, shown_step(v.error), v_hand,
                a.value, a.error, shown_step(a.error), c[0], c[1], c[2], dc
            );
        }
    }

    // Also save Item 3 (single turned upright) and Item 9 (two turned uprights joined) for hidden window checks
    if tag() == "r2-trial" {
        let up_pts = [[0.0, 0.0], [20.0, 0.0], [20.0, 1.5], [16.0, 10.0], [0.0, 10.0]];
        let build_xz = |d: &mut Document| -> ItemId {
            let sk = d.add_sketch(Plane::Xz);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: up_pts[0],
                    segments: vec![
                        Segment::Line { to: up_pts[1] },
                        Segment::Line { to: up_pts[2] },
                        Segment::Line { to: up_pts[3] },
                        Segment::Line { to: up_pts[4] },
                        Segment::Line { to: up_pts[0] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 200.0).unwrap();
            chamfer_at(d, ex, 1.49999, [20.0, 100.0, 0.0])
        };

        // Item 3: single turned upright (rotation = [90, 0, 0])
        let mut d1 = Document::new();
        let c0 = build_xz(&mut d1);
        d1.set_rotation(c0, [90.0, 0.0, 0.0]);
        let p1 = PathBuf::from(
            "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/r2/windows/single_upright.solid.unchecked",
        );
        d1.save(&p1).unwrap();

        // Item 9: two turned uprights joined (72750.006 mm^3 by hand)
        let mut d2 = Document::new();
        let c1 = build_xz(&mut d2);
        let c2 = build_xz(&mut d2);
        d2.set_rotation(c1, [90.0, 0.0, 0.0]);
        d2.set_rotation(c2, [90.0, 0.0, 0.0]);
        d2.set_position(c2, [50.0, 0.0, 0.0]);
        let _u = d2.combine(CombineMode::Union, &[c1, c2]).unwrap();
        let p2 = PathBuf::from(
            "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/r2/windows/two_uprights_union.solid.unchecked",
        );
        d2.save(&p2).unwrap();
    }
}

#[test]
fn item8_ordinary_50_and_tracked() {
    // Part A: 50 ordinary Chamfers far from any contact, INCLUDING ordinary Chamfers followed by
    // separated Pattern/Union and touching Union/Mirror (with and without curved intersections!)
    let ord_path = format!("{}/{}-item8-ordinary.tsv", tables_dir(), tag());
    let mut fo = std::fs::File::create(&ord_path).unwrap();
    writeln!(
        fo,
        "case\troute\tv_raw\tv_err\tv_step\ta_raw\ta_err\ta_step\tcx\tcy\tcz\tc_err\tc_step\treason"
    )
    .unwrap();

    let mut write_row = |name: &str, d: &Document, id: ItemId| {
        match built(&d.tagged_solid_of(id).unwrap()) {
            Ok(m) => {
                let route = if m.exact { "exact" } else { "about" };
                let v = m.shown_volume(0.0);
                let a = m.shown_area(0.0);
                let (c, dc) = m.shown_centre(0.0);
                let reason = m.approximation_reason().unwrap_or("-");
                writeln!(
                    fo,
                    "{name}\t{route}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15}\t{:.15}\t{:.15e}\t{}\t{reason}",
                    v.value, v.error, shown_step(v.error),
                    a.value, a.error, shown_step(a.error),
                    c[0], c[1], c[2], dc, shown_step(dc)
                )
                .unwrap();
            }
            Err(e) => {
                writeln!(fo, "{name}\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{}", e.message.replace('\t', " ")).unwrap();
            }
        }
    };

    // 1. Boxes (8)
    for (i, &(w, h, dep, s)) in [
        (20., 16., 12., 1.0),
        (30., 20., 10., 2.5),
        (50., 50., 50., 4.0),
        (100., 40., 25., 3.0),
        (8., 8., 8., 0.5),
        (200., 80., 60., 5.0),
        (15., 25., 25., 1.25),
        (42., 18., 16., 0.8),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, b, s, [0.0, h / 2.0, dep / 2.0]);
        write_row(&format!("box_{i}"), &d, ch);
    }

    // 2. Cylinders' rims (8)
    for (i, &(r, h, s)) in [
        (10., 20., 1.0),
        (15., 30., 2.0),
        (6., 12., 0.5),
        (25., 40., 3.0),
        (12., 18., 1.5),
        (8., 24., 0.8),
        (20., 35., 2.5),
        (5., 10., 0.4),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: r, height: h });
        d.set_position(c, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, c, s, [r, h / 2.0, 0.0]);
        write_row(&format!("cyl_{i}"), &d, ch);
    }

    // 3. Lofts (6)
    for (i, &(dx, dy, s)) in [
        (0., 0., 1.0),
        (2., 0., 1.2),
        (0., 2., 0.8),
        (1.5, 1.5, 1.5),
        (-1., 1., 1.0),
        (3., 0.5, 0.6),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.sketch_add(s0, Outline::Rect { center: [10., 7.], size: [20., 14.] }).unwrap();
        let s1 = d.add_sketch(Plane::Xy);
        d.set_position(s1, [dx, dy, 18.]);
        d.sketch_add(s1, Outline::Rect { center: [10., 7.], size: [16., 10.] }).unwrap();
        let lf = d.loft(&[s0, s1]).unwrap();
        let ch = chamfer_at(&mut d, lf, s, [10.0, 0.0, 0.0]);
        write_row(&format!("loft_{i}"), &d, ch);
    }

    // 4. After Shell (6)
    for (i, &(w, h, dep, wall, s)) in [
        (30., 20., 20., 2.0, 0.8),
        (40., 24., 24., 3.0, 1.0),
        (25., 16., 18., 2.5, 0.6),
        (50., 30., 20., 4.0, 1.5),
        (36., 18., 22., 2.0, 0.5),
        (28., 22., 28., 3.0, 1.2),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let sh = d
            .shell(
                b,
                wall,
                Some(FacePick {
                    point: [0.0, h / 2.0, 0.0],
                    normal: [0.0, 1.0, 0.0],
                }),
            )
            .unwrap();
        let ch = chamfer_at(&mut d, sh, s, [0.0, -h / 2.0, dep / 2.0]);
        write_row(&format!("after_shell_{i}"), &d, ch);
    }

    // 5. Ordinary Chamfer FOLLOWED BY separated Pattern / Union / Mirror (10)
    //    (Specifically probes Suspect 1: chamfered=true, distance=0 into separated_union / joined!)
    for (i, &(s, sp)) in [(1.0, 30.0), (1.5, 40.0), (2.0, 200.0), (0.8, 2000.0)].iter().enumerate() {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 16., height: 12., depth: 14. });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, b, s, [0.0, 6.0, 7.0]);
        let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }).unwrap();
        d.set_whole_body(pat, true);
        write_row(&format!("ord_ch_then_pat_{i}"), &d, pat);
    }
    // Ordinary chamfered cylinder FOLLOWED BY separated Pattern (curved ordinary!)
    for (i, &(r, s, sp)) in [(10., 1.0, 30.0), (12., 1.5, 50.0)].iter().enumerate() {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: r, height: 20.0 });
        d.set_position(c, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, c, s, [r, 10.0, 0.0]);
        let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }).unwrap();
        d.set_whole_body(pat, true);
        write_row(&format!("ord_cyl_ch_then_pat_{i}"), &d, pat);
    }
    // Ordinary chamfered box + crossing-cylinder hole FOLLOWED BY touching Union and touching Mirror (4)
    // (Specifically probes whether joined() picks up pre-existing curved BSpline trim gap as a false weld!)
    for (i, &(touch_mirror, with_cyl)) in [(false, false), (true, false), (false, true), (true, true)].iter().enumerate() {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 14., depth: 16. });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let base = if with_cyl {
            let c1 = d.add(ShapeKind::Cylinder);
            d.set_shape(c1, Shape::Cylinder { radius: 2.5, height: 20.0 });
            d.set_position(c1, [0.0, 0.0, 0.0]);
            let c2 = d.add(ShapeKind::Cylinder);
            d.set_shape(c2, Shape::Cylinder { radius: 2.0, height: 20.0 });
            d.set_rotation(c2, [0.0, 0.0, 90.0]);
            d.set_position(c2, [0.0, 0.0, 0.0]);
            let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
            d.combine(CombineMode::Cut, &[b, u]).unwrap()
        } else {
            b
        };
        let ch = chamfer_at(&mut d, base, 1.0, [0.0, -7.0, -8.0]);
        let root = if touch_mirror {
            d.mirror_with_mode(ch, Plane3::Yz, -10.0, true, true).unwrap()
        } else {
            let other = d.duplicate(&[ch])[0];
            d.set_position(other, [20.0, 0.0, 0.0]);
            d.combine(CombineMode::Union, &[ch, other]).unwrap()
        };
        write_row(&format!("ord_touch_join_{i}"), &d, root);
    }

    // 6. Two-edge (6) and tangent chains (6) = 12 more => total 50 ordinary Chamfers!
    for (i, &(s, p1, p2)) in [
        (1.0, [0., 6., 7.], [0., -6., 7.]),
        (1.5, [0., 6., 7.], [8., 6., 0.]),
        (2.0, [0., 6., 7.], [0., 6., -7.]),
        (1.2, [8., 0., 7.], [-8., 0., 7.]),
        (0.75, [0., 6., 7.], [0., 6., -7.]),
        (1.75, [8., 0., 7.], [0., -6., 7.]),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 16., height: 12., depth: 14. });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let m = built(&d.tagged_solid_of(b).unwrap()).unwrap();
        let ix1 = m.edge_at(p1).unwrap();
        let ix2 = m.edge_at(p2).unwrap();
        let ch = d.chamfer(b, s, vec![p1, p2]).unwrap();
        d.set_pick_names(ch, vec![m.edge_name_at(ix1 as usize, p1), m.edge_name_at(ix2 as usize, p2)]);
        write_row(&format!("two_edges_{i}"), &d, ch);
    }
    for (i, &(r, l, s)) in [
        (4., 20., 0.8),
        (6., 30., 1.5),
        (5., 18., 1.0),
        (8., 24., 2.0),
        (3., 15., 0.6),
        (7., 28., 1.2),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.sketch_add(
            sk,
            Outline::Path {
                start: [0.0, 0.0],
                segments: vec![
                    Segment::Line { to: [l, 0.0] },
                    Segment::Arc { through: [l + r, r], to: [l, 2.0 * r] },
                    Segment::Line { to: [0.0, 2.0 * r] },
                    Segment::Arc { through: [-r, r], to: [0.0, 0.0] },
                ],
            },
        )
        .unwrap();
        let ex = d.extrude(sk, 16.0).unwrap();
        let ch = chamfer_at(&mut d, ex, s, [l / 2.0, 0.0, 0.0]);
        write_row(&format!("chain_{i}"), &d, ch);
    }

    eprintln!("[item8_ordinary] tag={} count=50", tag());

    // Part B: All 237 tracked roots from notes/chamferweld2-evidence/parts3.tsv (4 worker threads)
    let list_text = std::fs::read_to_string(
        "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/notes/chamferweld2-evidence/parts3.tsv",
    )
    .unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let entries: Vec<(String, u64)> = list_text
        .lines()
        .skip(1)
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            let first = l.split('\t').next()?;
            let (p, r) = first.rsplit_once(" #")?;
            let root: u64 = r.parse().ok()?;
            let key = (p.to_string(), root);
            if seen.insert(key.clone()) { Some(key) } else { None }
        })
        .collect();

    let n = entries.len();
    let results: Arc<std::sync::Mutex<Vec<Option<String>>>> = Arc::new(std::sync::Mutex::new(vec![None; n]));
    let next_idx = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let entries = Arc::new(entries);
    let mut handles = Vec::new();
    for _ in 0..4 {
        let entries = Arc::clone(&entries);
        let results = Arc::clone(&results);
        let next_idx = Arc::clone(&next_idx);
        handles.push(std::thread::spawn(move || {
            for _ in 0..entries.len() {
                let idx = next_idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if idx >= entries.len() {
                    break;
                }
                let (rel, root_id) = &entries[idx];
                let full = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
                let line = match Document::open(&full) {
                    Ok(doc) => match doc.tagged_solid_of(*root_id) {
                        Some(solid) => match built(&solid) {
                            Ok(m) => {
                                let route = if m.exact { "exact" } else { "about" };
                                let v = m.shown_volume(0.0);
                                let a = m.shown_area(0.0);
                                let (c, dc) = m.shown_centre(0.0);
                                let reason = m.approximation_reason().unwrap_or("-");
                                format!(
                                    "{rel}\t{root_id}\t{route}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15}\t{:.15}\t{:.15e}\t{}\t{reason}",
                                    v.value, v.error, shown_step(v.error),
                                    a.value, a.error, shown_step(a.error),
                                    c[0], c[1], c[2], dc, shown_step(dc)
                                )
                            }
                            Err(e) => format!(
                                "{rel}\t{root_id}\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{}",
                                e.message.replace('\t', " ")
                            ),
                        },
                        None => format!("{rel}\t{root_id}\tmissing_root\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-"),
                    },
                    Err(e) => format!("{rel}\t{root_id}\topen_err\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{e}"),
                };
                results.lock().unwrap()[idx] = Some(line);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let tr_path = format!("{}/{}-item8-tracked.tsv", tables_dir(), tag());
    let mut ft = std::fs::File::create(&tr_path).unwrap();
    writeln!(
        ft,
        "file\troot\troute\tv_raw\tv_err\tv_step\ta_raw\ta_err\ta_step\tcx\tcy\tcz\tc_err\tc_step\treason"
    )
    .unwrap();
    let res = results.lock().unwrap();
    for line in res.iter() {
        writeln!(ft, "{}", line.as_deref().unwrap()).unwrap();
    }
    eprintln!("[item8_tracked] tag={} count={n}", tag());
}
