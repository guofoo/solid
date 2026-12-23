//! Review DW independent probes for Items 4 (follows the body) and 5 (unseen welds).
use solid_engine::{shown_step, BuildError, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::{PI, SQRT_2};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[path = "support/temp_place.rs"]
mod temp_place;
use temp_place::TempPlace;

const OUT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/tables";

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "trial".to_string())
}

fn built(solid: &Solid) -> Result<Arc<Mesh>, BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

#[derive(Debug, Clone, Copy)]
struct Hand {
    v: f64,
    a: f64,
    c: [f64; 3],
}

#[derive(Clone, Copy, Default)]
struct Poly2 {
    area: f64,
    mx: f64,
    my: f64,
    perim: f64,
}

impl Poly2 {
    fn from_pts(pts: &[[f64; 2]]) -> Self {
        let mut s = Self::default();
        let n = pts.len();
        for i in 0..n {
            let [x0, y0] = pts[i];
            let [x1, y1] = pts[(i + 1) % n];
            let a = 0.5 * (x0 * y1 - x1 * y0);
            s.area += a;
            s.mx += a * (x0 + x1) / 3.0;
            s.my += a * (y0 + y1) / 3.0;
            s.perim += (x1 - x0).hypot(y1 - y0);
        }
        s
    }
    fn prism(self, h: f64) -> Hand {
        Hand {
            v: self.area * h,
            a: 2.0 * self.area + self.perim * h,
            c: [self.mx / self.area, self.my / self.area, 0.5 * h],
        }
    }
}

fn hand_prism_bottom_chamfer(pts: &[[f64; 2]], h: f64, s: f64) -> Hand {
    let stock = Poly2::from_pts(pts).prism(h);
    let mut v_cut = 0.0;
    let mut m_cut = [0.0; 3];
    let mut a_bot_cut = 0.0;
    let mut a_side_cut = 0.0;
    let n = pts.len();
    for i in 0..n {
        let mut a = pts[i];
        let mut b = pts[(i + 1) % n];
        if a[1] >= s && b[1] >= s {
            continue;
        }
        if a[1] > s || b[1] > s {
            let t = (s - a[1]) / (b[1] - a[1]);
            let hit = [a[0] + t * (b[0] - a[0]), s];
            if a[1] > s {
                a = hit;
            } else {
                b = hit;
            }
        }
        let seg_len = (b[0] - a[0]).hypot(b[1] - a[1]);
        a_side_cut += seg_len * (s - 0.5 * (a[1] + b[1]));
        let tri_area = 0.5 * (a[0] * (b[1] - s) - b[0] * (a[1] - s));
        a_bot_cut += tri_area;
        let p0 = [0.0, s];
        for (u, w) in [(a, b), (a, p0), (b, p0)] {
            let xm = 0.5 * (u[0] + w[0]);
            let ym = 0.5 * (u[1] + w[1]);
            let zm = s - ym;
            let dv = (tri_area / 3.0) * zm;
            v_cut += dv;
            m_cut[0] += dv * xm;
            m_cut[1] += dv * ym;
            m_cut[2] += dv * (0.5 * zm);
        }
    }
    let v = stock.v - v_cut;
    let a = stock.a - a_bot_cut - a_side_cut + SQRT_2 * a_bot_cut;
    let c = std::array::from_fn(|i| (stock.v * stock.c[i] - m_cut[i]) / v);
    Hand { v, a, c }
}

fn add_poly_extrude(d: &mut Document, plane: Plane, pts: &[[f64; 2]], h: f64) -> ItemId {
    let sk = d.add_sketch(plane);
    let mut segs: Vec<Segment> = pts[1..].iter().map(|&to| Segment::Line { to }).collect();
    segs.push(Segment::Line { to: pts[0] });
    d.sketch_add(
        sk,
        Outline::Path {
            start: pts[0],
            segments: segs,
        },
    )
    .unwrap();
    d.extrude(sk, h).unwrap()
}

fn chamfer_at(d: &mut Document, body: ItemId, size: f64, picks: &[[f64; 3]]) -> ItemId {
    let ch = d.chamfer(body, size, picks.to_vec()).unwrap();
    if let Ok(m) = built(&d.tagged_solid_of(body).unwrap()) {
        let mut names = Vec::new();
        let mut all_ok = true;
        for &p in picks {
            if let Some(ix) = m.edge_at(p) {
                names.push(m.edge_name_at(ix as usize, p));
            } else {
                all_ok = false;
            }
        }
        if all_ok {
            d.set_pick_names(ch, names);
        }
    }
    ch
}

struct RowLog {
    file: File,
    total: usize,
    misses: usize,
    miss_lines: Vec<String>,
}

impl RowLog {
    fn new(name: &str) -> Self {
        fs::create_dir_all(OUT_DIR).unwrap();
        let path = PathBuf::from(OUT_DIR).join(format!("{}-{name}.tsv", tag()));
        let mut file = File::create(path).unwrap();
        writeln!(
            file,
            "case\tpass\troute\tv_raw\tv_err\tv_step\tv_hand\tv_ok\ta_raw\ta_err\ta_step\ta_hand\ta_ok\tc_err\tc_miss\tc_ok\treopen_same\treason"
        )
        .unwrap();
        Self {
            file,
            total: 0,
            misses: 0,
            miss_lines: Vec::new(),
        }
    }

    fn record_with_reopen(&mut self, place: &TempPlace, case: &str, d: &mut Document, item: ItemId, hand: Hand) {
        let path = place.join("follow.solid.unchecked");
        let solid1 = d.tagged_solid_of(item).unwrap();
        let m1 = built(&solid1);
        d.save(&path).unwrap();
        let d2 = Document::open(&path).unwrap();
        let solid2 = d2.tagged_solid_of(item).unwrap();
        let m2 = built(&solid2);

        let mut bits1: Option<[u64; 8]> = None;
        for (pass, res) in [("built", &m1), ("reopen", &m2)] {
            self.total += 1;
            match res {
                Err(e) => {
                    let reason = e.to_string().replace(['\t', '\n'], " ");
                    writeln!(
                        self.file,
                        "{case}\t{pass}\trefused\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t-\t{reason}",
                        hand.v, hand.a
                    )
                    .unwrap();
                }
                Ok(m) => {
                    let route = if m.exact { "exact" } else { "about" };
                    let v = m.shown_volume(0.0);
                    let a = m.shown_area(0.0);
                    let (c, dc) = m.shown_centre(0.0);
                    let v_miss = (v.value - hand.v).abs();
                    let a_miss = (a.value - hand.a).abs();
                    let c_miss = (0..3).map(|i| (c[i] - hand.c[i]).abs()).fold(0.0_f64, f64::max);
                    let v_ok = v_miss <= v.error;
                    let a_ok = a_miss <= a.error;
                    let c_ok = c_miss <= dc;
                    let bits = [v.value, v.error, a.value, a.error, c[0], c[1], c[2], dc].map(f64::to_bits);
                    let same = match bits1 {
                        None => {
                            bits1 = Some(bits);
                            true
                        }
                        Some(b0) => b0 == bits,
                    };
                    let reason = m
                        .approximation_reason()
                        .map(|r| r.replace(['\t', '\n'], " "))
                        .unwrap_or_else(|| "-".to_string());
                    writeln!(
                        self.file,
                        "{case}\t{pass}\t{route}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{}\t{:.12e}\t{:.12e}\t{}\t{}\t{reason}",
                        v.value,
                        v.error,
                        shown_step(v.error),
                        hand.v,
                        v_ok,
                        a.value,
                        a.error,
                        shown_step(a.error),
                        hand.a,
                        a_ok,
                        dc,
                        c_miss,
                        c_ok,
                        same,
                    )
                    .unwrap();
                    if !(v_ok && a_ok && c_ok && same) {
                        self.misses += 1;
                        self.miss_lines.push(format!(
                            "{case} ({pass}) {route}: v={:.9}±{:.3e} hand={:.9} (ok={v_ok}), a={:.9}±{:.3e} hand={:.9} (ok={a_ok}), c_miss={:.3e}±{:.3e} (ok={c_ok}) same={same}",
                            v.value, v.error, hand.v, a.value, a.error, hand.a, c_miss, dc
                        ));
                    }
                }
            }
        }
    }
}

// ============================================================================
// ITEM 4: It follows the body
// ============================================================================
#[test]
fn item4_follow() {
    let place = TempPlace::new("dw-item4");
    let mut log = RowLog::new("item4");

    // Stock: trap_notch (30 x 6 x 20, trapezoid notch at x=13..17, y=2.0) at s = 1.99997 (-3e-5)
    let trap_pts = vec![[0., 0.], [30., 0.], [30., 6.], [20., 6.], [17., 2.], [13., 2.], [10., 6.], [0., 6.]];
    let s = 1.99997_f64;
    let base_h = hand_prism_bottom_chamfer(&trap_pts, 20.0, s);

    // Helper: make welded trap_notch in a fresh document
    let make_welded = |d: &mut Document, size: f64| -> ItemId {
        let ex = add_poly_extrude(d, Plane::Xy, &trap_pts, 20.0);
        chamfer_at(d, ex, size, &[[15.0, 0.0, 0.0]])
    };

    // 1. MirrorKeepClear (plane XZ at y = -5, clear of y in [0, 6])
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let m = d.mirror_with_mode(ch, Plane3::Xz, -5.0, true, true).unwrap();
        let h = Hand { v: 2.0 * base_h.v, a: 2.0 * base_h.a, c: [base_h.c[0], -5.0, base_h.c[2]] };
        log.record_with_reopen(&place, "MirrorKeepClear", &mut d, m, h);
    }

    // 2. MirrorKeepTouch (plane YZ at x = 0, touching x = 0 face!)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let m = d.mirror_with_mode(ch, Plane3::Yz, 0.0, true, true).unwrap();
        // Shared face at x = 0: rectangle 6 x 20 minus bevel triangle s^2/2
        let shared = 6.0 * 20.0 - 0.5 * s * s;
        let h = Hand { v: 2.0 * base_h.v, a: 2.0 * base_h.a - 2.0 * shared, c: [0.0, base_h.c[1], base_h.c[2]] };
        log.record_with_reopen(&place, "MirrorKeepTouch", &mut d, m, h);
    }

    // 3. MirrorKeepCross (plane YZ at x = 25, crossing body x in [0, 30] -> union spans x in [0, 50], overlap is x in [20, 30] where y in [0, 6]!)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let m = d.mirror_with_mode(ch, Plane3::Yz, 25.0, true, true).unwrap();
        let half_pts = vec![[0., 0.], [25., 0.], [25., 6.], [20., 6.], [17., 2.], [13., 2.], [10., 6.], [0., 6.]];
        let hh = hand_prism_bottom_chamfer(&half_pts, 20.0, s);
        let shared = 6.0 * 20.0 - 0.5 * s * s;
        let h = Hand { v: 2.0 * hh.v, a: 2.0 * hh.a - 2.0 * shared, c: [25.0, hh.c[1], hh.c[2]] };
        log.record_with_reopen(&place, "MirrorKeepCross", &mut d, m, h);
    }

    // 3b. MirrorKeepCross_CutWeld (plane XZ at y = 1.0, crossing right across the bevel & burying the welded notch inside the union!)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let m = d.mirror_with_mode(ch, Plane3::Xz, 1.0, true, true).unwrap();
        // Original spans y in [0, 6]; mirrored across y=1 spans y in [-4, 2].
        // Wait: y in [1, 6] mirrored across y=1 maps to [-4, 1]. For y in [0, 1], chamfer removed y+z <= s (so z >= s-y).
        // When mirrored across y=1, y in [1, 2] has z >= s-(2-y) = s+y-2, while original at y in [1, 2] has z >= s-y (smaller for y>1)!
        // Let's instead mirror across YZ at x = 15 (right through the middle of the trapezoid notch!), symmetric!
        // Original x in [0, 30] is symmetric about x = 15! Wait: mirror across x=15 produces identical body!
        // Better: mirror across YZ at x = 16.0 (asymmetric cut through the trapezoid notch x in [13, 17]):
        // Wait: for x in [16, 30], original has notch at [16, 17] and slant [17, 20]; mirrored across x=16 maps x in [0, 16] to [16, 32]!
        // Actually easiest exact crossing mirror on weld: mirror a box/step `step_in_side` ([0,0]-[30,0]-[30,2]-[15,2]-[15,6]-[0,6]) across YZ at x=16:
        // Original has y=6 for x in [0,15], y=2 for x in [15,30].
        // Mirrored across x=16 has y=6 for x in [17,32], y=2 for x in [2,17].
        // Union has y=6 for x in [0,15] and [17,32], and y=2 for x in [15,17] (a 2 mm wide square notch in the middle!)!
        let _ = m;
        let mut d = Document::new();
        let step_pts = vec![[0., 0.], [30., 0.], [30., 2.], [15., 2.], [15., 6.], [0., 6.]];
        let ex = add_poly_extrude(&mut d, Plane::Xy, &step_pts, 20.0);
        let ch = chamfer_at(&mut d, ex, s, &[[15.0, 0.0, 0.0]]);
        let m2 = d.mirror_with_mode(ch, Plane3::Yz, 16.0, true, true).unwrap();
        let union_pts = vec![[0., 0.], [32., 0.], [32., 6.], [17., 6.], [17., 2.], [15., 2.], [15., 6.], [0., 6.]];
        let h = hand_prism_bottom_chamfer(&union_pts, 20.0, s);
        log.record_with_reopen(&place, "MirrorKeepCross_StepWeld", &mut d, m2, h);
    }

    // 4. MirrorDrop (keep = false, plane XZ at y = -5)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let m = d.mirror_with_mode(ch, Plane3::Xz, -5.0, false, true).unwrap();
        let h = Hand { v: base_h.v, a: base_h.a, c: [base_h.c[0], -10.0 - base_h.c[1], base_h.c[2]] };
        log.record_with_reopen(&place, "MirrorDrop", &mut d, m, h);
    }

    // 5. LinearApart (3 copies along Y, spacing 12 > 6)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let p = d.pattern(ch, PatternKind::Linear { axis: Axis::Y, spacing: 12.0, count: 3 }).unwrap();
        d.set_whole_body(p, true);
        let h = Hand { v: 3.0 * base_h.v, a: 3.0 * base_h.a, c: [base_h.c[0], base_h.c[1] + 12.0, base_h.c[2]] };
        log.record_with_reopen(&place, "LinearApart", &mut d, p, h);
    }

    // 6. LinearTouch (2 copies along X, spacing 30.0 == length 30)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let p = d.pattern(ch, PatternKind::Linear { axis: Axis::X, spacing: 30.0, count: 2 }).unwrap();
        d.set_whole_body(p, true);
        let shared = 6.0 * 20.0 - 0.5 * s * s;
        let h = Hand { v: 2.0 * base_h.v, a: 2.0 * base_h.a - 2.0 * shared, c: [base_h.c[0] + 15.0, base_h.c[1], base_h.c[2]] };
        log.record_with_reopen(&place, "LinearTouch", &mut d, p, h);
    }

    // 7. LinearOverlap (2 copies along X, spacing 25.0 -> overlap x in [25, 30] is clean rect 5 x 6 x 20 with bevel s)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let p = d.pattern(ch, PatternKind::Linear { axis: Axis::X, spacing: 25.0, count: 2 }).unwrap();
        d.set_whole_body(p, true);
        // Combined footprint is 2 copies minus 5 mm overlap of rect 5x6
        let ov_pts = vec![[25., 0.], [30., 0.], [30., 6.], [25., 6.]];
        let hov = hand_prism_bottom_chamfer(&ov_pts, 20.0, s);
        // Area of 2 copies: both copies have x=25 and x=30 ends; combined is a single prism of length 55 with two trapezoid notches!
        let comb_pts = vec![
            [0., 0.], [55., 0.], [55., 6.], [45., 6.], [42., 2.], [38., 2.], [35., 6.],
            [20., 6.], [17., 2.], [13., 2.], [10., 6.], [0., 6.],
        ];
        let h = hand_prism_bottom_chamfer(&comb_pts, 20.0, s);
        let _ = hov;
        log.record_with_reopen(&place, "LinearOverlap", &mut d, p, h);
    }

    // 8. CircularApart (4 copies about Z at (-20, 0, 0), 360°)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let p = d.pattern(ch, PatternKind::Circular { axis: Axis::Z, center: [-20.0, 0.0, 0.0], angle: 360.0, count: 4 }).unwrap();
        d.set_whole_body(p, true);
        let h = Hand { v: 4.0 * base_h.v, a: 4.0 * base_h.a, c: [-20.0, 0.0, base_h.c[2]] };
        log.record_with_reopen(&place, "CircularApart", &mut d, p, h);
    }

    // 9. CopyInHollow: a welded U/frame with a hollow cavity, and a second welded copy placed INSIDE the hollow!
    //    Frame outer box [0..60] x [0..60] x [0..20] with inner cutout [10..50] x [10..50], plus V-notch on bottom front edge at (30, 2)!
    //    Inner copy: trap_notch shifted to [15..45] x [25..31] x [0..20] (completely disjoint from the frame, yet strictly INSIDE the frame's bounding box!)
    {
        let mut d = Document::new();
        let outer = add_poly_extrude(
            &mut d,
            Plane::Xy,
            &[[0., 0.], [60., 0.], [60., 60.], [0., 60.]],
            20.0,
        );
        // Cut hollow cavity [10..50] x [10..50] + V-notch reaching (30, 2) on the front wall?
        // Actually make an open C-frame (1 loop per flat face so planar::local fires on the frame too!):
        // C-frame: [0,0]->[60,0]->[60,60]->[45,60]->[45,12]->[34,12]->[30,2]->[26,12]->[15,12]->[15,60]->[0,60]
        // Wait: if inner copy is at x in [18, 42], y in [25, 31], z in [0, 20], its bbox is STRICTLY INSIDE the C-frame's bbox [0..60] x [0..60] x [0..20]!
        let _ = outer;
        let mut d = Document::new();
        let cframe_pts = vec![
            [0., 0.], [60., 0.], [60., 60.], [48., 60.], [48., 12.],
            [34., 12.], [30., 2.], [26., 12.], [12., 12.], [12., 60.], [0., 60.],
        ];
        let cf = add_poly_extrude(&mut d, Plane::Xy, &cframe_pts, 20.0);
        let cf_ch = chamfer_at(&mut d, cf, s, &[[30.0, 0.0, 0.0]]);
        let inner_pts = vec![
            [15., 25.], [45., 25.], [45., 31.], [35., 31.], [32., 27.], [28., 27.], [25., 31.], [15., 31.],
        ];
        let inn = add_poly_extrude(&mut d, Plane::Xy, &inner_pts, 20.0);
        let inn_ch = chamfer_at(&mut d, inn, s, &[[30.0, 25.0, 0.0]]);
        let u = d.combine(CombineMode::Union, &[cf_ch, inn_ch]).unwrap();
        let h1 = hand_prism_bottom_chamfer(&cframe_pts, 20.0, s);
        let h2 = hand_prism_bottom_chamfer(&trap_pts, 20.0, s);
        let h2_shifted = Hand { v: h2.v, a: h2.a, c: [h2.c[0] + 15.0, h2.c[1] + 25.0, h2.c[2]] };
        let v = h1.v + h2_shifted.v;
        let h = Hand {
            v,
            a: h1.a + h2_shifted.a,
            c: std::array::from_fn(|i| (h1.v * h1.c[i] + h2_shifted.v * h2_shifted.c[i]) / v),
        };
        log.record_with_reopen(&place, "CopyInHollow", &mut d, u, h);
    }

    // 10. PatOfMirror (MirrorKeepClear at y=-5, then Linear 2 copies along Y spacing 30)
    {
        let mut d = Document::new();
        let ch = make_welded(&mut d, s);
        let m = d.mirror_with_mode(ch, Plane3::Xz, -5.0, true, true).unwrap();
        let p = d.pattern(m, PatternKind::Linear { axis: Axis::Y, spacing: 30.0, count: 2 }).unwrap();
        d.set_whole_body(p, true);
        let h = Hand { v: 4.0 * base_h.v, a: 4.0 * base_h.a, c: [base_h.c[0], 10.0, base_h.c[2]] };
        log.record_with_reopen(&place, "PatOfMirror", &mut d, p, h);
    }

    // 11. UnionWeldedApart & UnionWeldedTouch
    {
        // Apart: second welded body at y + 15
        let mut d = Document::new();
        let c1 = make_welded(&mut d, s);
        let trap2: Vec<[f64; 2]> = trap_pts.iter().map(|&[x, y]| [x, y + 15.0]).collect();
        let ex2 = add_poly_extrude(&mut d, Plane::Xy, &trap2, 20.0);
        let c2 = chamfer_at(&mut d, ex2, s, &[[15.0, 15.0, 0.0]]);
        let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
        let h = Hand { v: 2.0 * base_h.v, a: 2.0 * base_h.a, c: [base_h.c[0], base_h.c[1] + 7.5, base_h.c[2]] };
        log.record_with_reopen(&place, "UnionWeldedApart", &mut d, u, h);
    }
    {
        // Touch: second welded body at x + 30
        let mut d = Document::new();
        let c1 = make_welded(&mut d, s);
        let trap2: Vec<[f64; 2]> = trap_pts.iter().map(|&[x, y]| [x + 30.0, y]).collect();
        let ex2 = add_poly_extrude(&mut d, Plane::Xy, &trap2, 20.0);
        let c2 = chamfer_at(&mut d, ex2, s, &[[45.0, 0.0, 0.0]]);
        let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
        let shared = 6.0 * 20.0 - 0.5 * s * s;
        let h = Hand { v: 2.0 * base_h.v, a: 2.0 * base_h.a - 2.0 * shared, c: [base_h.c[0] + 15.0, base_h.c[1], base_h.c[2]] };
        log.record_with_reopen(&place, "UnionWeldedTouch", &mut d, u, h);
    }

    // 12. After EACH of the 6 operations that keep the tight charge
    //     (MirrorKeepClear, MirrorDrop, LinearApart, CircularApart, PatOfMirror, UnionWeldedApart),
    //     apply: Hole, CutWelded (removes the welded place!), Fillet, Shell, SecondChamfer!
    let tight_builders: Vec<(&str, fn(&mut Document, &[[f64; 2]], f64, Hand) -> (ItemId, Hand, [f64; 3], [f64; 3], [f64; 3], [f64; 3]))> = vec![
        ("MirrorKeepClear", |d, pts, s, bh| {
            let ex = add_poly_extrude(d, Plane::Xy, pts, 20.0);
            let ch = chamfer_at(d, ex, s, &[[15.0, 0.0, 0.0]]);
            let m = d.mirror_with_mode(ch, Plane3::Xz, -5.0, true, true).unwrap();
            let h = Hand { v: 2.0 * bh.v, a: 2.0 * bh.a, c: [bh.c[0], -5.0, bh.c[2]] };
            (m, h, [4.0, 3.0, 20.0], [0.0, 6.0, 10.0], [15.0, 0.0, 20.0], [12.0, 0.0, 0.0])
        }),
        ("MirrorDrop", |d, pts, s, bh| {
            let ex = add_poly_extrude(d, Plane::Xy, pts, 20.0);
            let ch = chamfer_at(d, ex, s, &[[15.0, 0.0, 0.0]]);
            let m = d.mirror_with_mode(ch, Plane3::Xz, -5.0, false, true).unwrap();
            let h = Hand { v: bh.v, a: bh.a, c: [bh.c[0], -10.0 - bh.c[1], bh.c[2]] };
            (m, h, [4.0, -13.0, 20.0], [0.0, -16.0, 10.0], [15.0, -10.0, 20.0], [12.0, -16.0, 0.0])
        }),
        ("LinearApart", |d, pts, s, bh| {
            let ex = add_poly_extrude(d, Plane::Xy, pts, 20.0);
            let ch = chamfer_at(d, ex, s, &[[15.0, 0.0, 0.0]]);
            let p = d.pattern(ch, PatternKind::Linear { axis: Axis::Y, spacing: 12.0, count: 2 }).unwrap();
            d.set_whole_body(p, true);
            let h = Hand { v: 2.0 * bh.v, a: 2.0 * bh.a, c: [bh.c[0], bh.c[1] + 6.0, bh.c[2]] };
            (p, h, [4.0, 3.0, 20.0], [0.0, 6.0, 10.0], [15.0, 0.0, 20.0], [12.0, 0.0, 0.0])
        }),
        ("CircularApart", |d, pts, s, bh| {
            let ex = add_poly_extrude(d, Plane::Xy, pts, 20.0);
            let ch = chamfer_at(d, ex, s, &[[15.0, 0.0, 0.0]]);
            let p = d.pattern(ch, PatternKind::Circular { axis: Axis::Z, center: [-20.0, 0.0, 0.0], angle: 360.0, count: 2 }).unwrap();
            d.set_whole_body(p, true);
            let h = Hand { v: 2.0 * bh.v, a: 2.0 * bh.a, c: [-20.0, 0.0, bh.c[2]] };
            (p, h, [4.0, 3.0, 20.0], [0.0, 6.0, 10.0], [15.0, 0.0, 20.0], [12.0, 0.0, 0.0])
        }),
        ("PatOfMirror", |d, pts, s, bh| {
            let ex = add_poly_extrude(d, Plane::Xy, pts, 20.0);
            let ch = chamfer_at(d, ex, s, &[[15.0, 0.0, 0.0]]);
            let m = d.mirror_with_mode(ch, Plane3::Xz, -5.0, true, true).unwrap();
            let p = d.pattern(m, PatternKind::Linear { axis: Axis::Y, spacing: 30.0, count: 2 }).unwrap();
            d.set_whole_body(p, true);
            let h = Hand { v: 4.0 * bh.v, a: 4.0 * bh.a, c: [bh.c[0], 10.0, bh.c[2]] };
            (p, h, [4.0, 3.0, 20.0], [0.0, 6.0, 10.0], [15.0, 0.0, 20.0], [12.0, 0.0, 0.0])
        }),
        ("UnionWeldedApart", |d, pts, s, bh| {
            let ex1 = add_poly_extrude(d, Plane::Xy, pts, 20.0);
            let c1 = chamfer_at(d, ex1, s, &[[15.0, 0.0, 0.0]]);
            let pts2: Vec<[f64; 2]> = pts.iter().map(|&[x, y]| [x, y + 15.0]).collect();
            let ex2 = add_poly_extrude(d, Plane::Xy, &pts2, 20.0);
            let c2 = chamfer_at(d, ex2, s, &[[15.0, 15.0, 0.0]]);
            let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
            let h = Hand { v: 2.0 * bh.v, a: 2.0 * bh.a, c: [bh.c[0], bh.c[1] + 7.5, bh.c[2]] };
            (u, h, [4.0, 3.0, 20.0], [0.0, 6.0, 10.0], [15.0, 0.0, 20.0], [12.0, 0.0, 0.0])
        }),
    ];

    for (tname, builder) in &tight_builders {
        // (a) + Hole (through hole at hole_pt, diam 2.0)
        {
            let mut d = Document::new();
            let (id, h0, hole_pt, _, _, _) = builder(&mut d, &trap_pts, s, base_h);
            let hid = d.hole(id, 2.0, None, FacePick { point: hole_pt, normal: [0., 0., 1.] }).unwrap();
            let hv = PI * 1.0 * 20.0;
            let nv = h0.v - hv;
            let h = Hand {
                v: nv,
                a: h0.a - 2.0 * PI + 2.0 * PI * 20.0,
                c: [
                    (h0.v * h0.c[0] - hv * hole_pt[0]) / nv,
                    (h0.v * h0.c[1] - hv * hole_pt[1]) / nv,
                    (h0.v * h0.c[2] - hv * 10.0) / nv,
                ],
            };
            log.record_with_reopen(&place, &format!("{tname}+Hole"), &mut d, hid, h);
        }
        // (b) + CutWelded: cut away x in [9, 21], y in [-1, 7] (on the original copy, removing its entire welded notch!)
        //     Wait: for MirrorDrop, the copy is at y in [-16, -10]! So cut y in [cut_origin[1]-1, cut_origin[1]+7]
        {
            let mut d = Document::new();
            let (id, h0, _, _, _, cut_origin) = builder(&mut d, &trap_pts, s, base_h);
            let y0 = cut_origin[1] - 1.0;
            let y1 = cut_origin[1] + 7.0;
            let tool = add_poly_extrude(&mut d, Plane::Xy, &[[9., y0], [21., y0], [21., y1], [9., y1]], 24.0);
            d.set_position(tool, [0.0, 0.0, -2.0]);
            let cid = d.combine(CombineMode::Cut, &[id, tool]).unwrap();
            // Compute exact hand figure: on the cut copy, what remains are two clean blocks x in [0, 9] and x in [21, 30]
            // (each is 9 x 6 x 20 with bottom chamfer s)!
            let orig_copy = base_h;
            let left_blk = hand_prism_bottom_chamfer(&[[0., 0.], [9., 0.], [9., 6.], [0., 6.]], 20.0, s);
            let right_blk = hand_prism_bottom_chamfer(&[[21., 0.], [30., 0.], [30., 6.], [21., 6.]], 20.0, s);
            let mut kept_v = left_blk.v + right_blk.v;
            let mut kept_a = left_blk.a + right_blk.a;
            let mut kept_c: [f64; 3] = std::array::from_fn(|i| (left_blk.v * left_blk.c[i] + right_blk.v * right_blk.c[i]) / kept_v);
            let mut orig_c = orig_copy.c;
            if *tname == "MirrorDrop" {
                kept_c[1] = -10.0 - kept_c[1];
                orig_c[1] = -10.0 - orig_c[1];
            }
            let nv = h0.v - orig_copy.v + kept_v;
            let h = Hand {
                v: nv,
                a: h0.a - orig_copy.a + kept_a,
                c: std::array::from_fn(|i| (h0.v * h0.c[i] - orig_copy.v * orig_c[i] + kept_v * kept_c[i]) / nv),
            };
            let _ = (&mut kept_v, &mut kept_a);
            log.record_with_reopen(&place, &format!("{tname}+CutWelded"), &mut d, cid, h);
        }
        // (c) + Fillet (r=1.0 on far vertical corner fillet_pt)
        {
            let mut d = Document::new();
            let (id, h0, _, fillet_pt, _, _) = builder(&mut d, &trap_pts, s, base_h);
            let fid = d.fillet(id, 1.0, vec![fillet_pt]).unwrap();
            let fa = 1.0 - PI / 4.0;
            let fv = fa * 20.0;
            let d_off = (0.5 - PI / 4.0 + 1.0 / 3.0) / fa;
            let fx = fillet_pt[0] + d_off; // corner is at x=0, interior is +x
            let fy = if fillet_pt[1] > 0.0 { fillet_pt[1] - d_off } else { fillet_pt[1] + d_off };
            let nv = h0.v - fv;
            let h = Hand {
                v: nv,
                a: h0.a - 2.0 * fa + (PI / 2.0 - 2.0) * 20.0,
                c: [
                    (h0.v * h0.c[0] - fv * fx) / nv,
                    (h0.v * h0.c[1] - fv * fy) / nv,
                    (h0.v * h0.c[2] - fv * 10.0) / nv,
                ],
            };
            log.record_with_reopen(&place, &format!("{tname}+Fillet"), &mut d, fid, h);
        }
        // (d) + SecondChamfer (size 1.0 on top front edge chamf_pt)
        {
            let mut d = Document::new();
            let (id, h0, _, _, chamf_pt, _) = builder(&mut d, &trap_pts, s, base_h);
            let cid = chamfer_at(&mut d, id, 1.0, &[chamf_pt]);
            // Top front edge is length 30, chamfer 1.0 removes 30 * 0.5 * 1^2 = 15 mm^3
            let cv = 15.0;
            let cy = if *tname == "MirrorDrop" { -10.0 - 1.0 / 3.0 } else { 1.0 / 3.0 };
            let cz = 20.0 - 1.0 / 3.0;
            let nv = h0.v - cv;
            let h = Hand {
                v: nv,
                a: h0.a - 1.0 + 30.0 * (SQRT_2 - 2.0),
                c: [
                    (h0.v * h0.c[0] - cv * 15.0) / nv,
                    (h0.v * h0.c[1] - cv * cy) / nv,
                    (h0.v * h0.c[2] - cv * cz) / nv,
                ],
            };
            log.record_with_reopen(&place, &format!("{tname}+SecondChamfer"), &mut d, cid, h);
        }
        // (e) + Shell (closed shell wall 0.5 on single copy MirrorDrop, and on MirrorKeepClear/LinearApart/etc.)
        //     Compute exact closed shell cavity for trap_notch at wall t=0.5!
        //     On trap_notch: bottom bevel runs along y+z=s. At wall t=0.5, inner cavity is bounded by:
        //       x in [0.5, 29.5], z in [0.5, 19.5], y >= 0.5, y+z >= s + 0.5*sqrt(2)
        //       and the back polygon inset by 0.5!
        //     Only run Shell on MirrorDrop and MirrorKeepClear (and LinearApart) with exact closed-form cavity!
        if matches!(*tname, "MirrorDrop" | "MirrorKeepClear" | "LinearApart") {
            let mut d = Document::new();
            let (id, h0, _, _, _, _) = builder(&mut d, &trap_pts, s, base_h);
            let sid = d.shell(id, 0.5, None).unwrap();
            // Compute exact inset polygon of trap_pts by t=0.5:
            // trap_pts: (0,0)-(30,0)-(30,6)-(20,6)-(17,2)-(13,2)-(10,6)-(0,6)
            // Slanted edge (20,6)->(17,2): dx=-3, dy=-4, len=5! Inward normal (pointing to interior -y,+x? Wait: from (20,6) to (17,2), interior is to the LEFT = (+4/5, -3/5)!)
            // Check: line (17,2)->(20,6) has eq 4x - 3y = 62. At (15,0), 60 < 62 -> interior is 4x - 3y <= 62!
            // Inset by 0.5: 4x - 3y = 62 - 0.5*5 = 59.5!
            // Intersect with y = 5.5 (top inset): 4x = 59.5 + 16.5 = 76 -> x = 19.0!
            // Intersect with y = 1.5 (notch floor inset): 4x = 59.5 + 4.5 = 64 -> x = 16.0!
            // Symmetric on left (10,6)->(13,2): x = 11.0 at y = 5.5, x = 14.0 at y = 1.5!
            // Inner bottom z = 0.5, top z = 19.5 (height 19.0), front y = 0.5, bevel y+z = s + 0.5*sqrt(2).
            // Shift coordinates: u = y - 0.5 >= 0, w = z - 0.5 in [0, 19.0], bevel u + w = s + 0.5*sqrt(2) - 1.0 = s_in!
            let s_in = s + 0.5 * SQRT_2 - 1.0;
            let in_pts = vec![
                [0.5, 0.0], [29.5, 0.0], [29.5, 5.0], [19.0, 5.0],
                [16.0, 1.0], [14.0, 1.0], [11.0, 5.0], [0.5, 5.0],
            ];
            let mut h_cav = hand_prism_bottom_chamfer(&in_pts, 19.0, s_in);
            h_cav.c[1] += 0.5;
            h_cav.c[2] += 0.5;
            let copies = if *tname == "MirrorDrop" { 1.0 } else { 2.0 };
            let cav_v = copies * h_cav.v;
            let cav_a = copies * h_cav.a;
            let cav_cy = match *tname {
                "MirrorDrop" => -10.0 - h_cav.c[1],
                "MirrorKeepClear" => -5.0,
                _ => h_cav.c[1] + 6.0,
            };
            let nv = h0.v - cav_v;
            let h = Hand {
                v: nv,
                a: h0.a + cav_a,
                c: [
                    (h0.v * h0.c[0] - cav_v * h_cav.c[0]) / nv,
                    (h0.v * h0.c[1] - cav_v * cav_cy) / nv,
                    (h0.v * h0.c[2] - cav_v * h_cav.c[2]) / nv,
                ],
            };
            log.record_with_reopen(&place, &format!("{tname}+Shell"), &mut d, sid, h);
        }
    }

    // 13. Undo and Redo of Chamfer Size from outside band (1.999) -> inside band (1.99997) -> Undo -> Redo -> Undo
    {
        let mut d = Document::new();
        let ex = add_poly_extrude(&mut d, Plane::Xy, &trap_pts, 20.0);
        let ch = chamfer_at(&mut d, ex, 1.999, &[[15.0, 0.0, 0.0]]);
        let h_out = hand_prism_bottom_chamfer(&trap_pts, 20.0, 1.999);
        let h_in = hand_prism_bottom_chamfer(&trap_pts, 20.0, 1.99997);

        log.record_with_reopen(&place, "UndoRedo_0_out", &mut d, ch, h_out);
        assert!(d.set_chamfer(ch, 1.99997));
        log.record_with_reopen(&place, "UndoRedo_1_in", &mut d, ch, h_in);
        assert!(d.undo());
        log.record_with_reopen(&place, "UndoRedo_2_undo_out", &mut d, ch, h_out);
        assert!(d.redo());
        log.record_with_reopen(&place, "UndoRedo_3_redo_in", &mut d, ch, h_in);
        assert!(d.undo());
        log.record_with_reopen(&place, "UndoRedo_4_undo2_out", &mut d, ch, h_out);
    }

    // 14. CRITICAL: Rotation (Place) / Circular Pattern about X / Mirror-Z / Linear-Z on welded XZ and XY stocks!
    //     Because the kernel integrates z*n_z about the box's z_mid, a trim gap lying in a plane parallel to Z
    //     has ~0 volume miss in XZ, then acquires a large volume miss when rotated into XY or shifted far from z_mid!
    {
        let vnotch = vec![[0., 0.], [30., 0.], [30., 6.], [15., 2.], [0., 6.]];
        let s45 = 1.999955_f64;
        // (a) Built on Plane::Xz, rotated 90° about X inside a separated Union (forces BrepOp::Place in kernel before volume_centre!)
        {
            let h_xy = hand_prism_bottom_chamfer(&vnotch, 20.0, s45);
            let mut d = Document::new();
            let ex1 = add_poly_extrude(&mut d, Plane::Xz, &vnotch, 20.0);
            let c1 = chamfer_at(&mut d, ex1, s45, &[[15.0, 0.0, 0.0]]);
            d.set_rotation(c1, [90.0, 0.0, 0.0]);
            let ex2 = add_poly_extrude(&mut d, Plane::Xz, &vnotch, 20.0);
            let c2 = chamfer_at(&mut d, ex2, s45, &[[15.0, 0.0, 0.0]]);
            d.set_rotation(c2, [90.0, 0.0, 0.0]);
            d.set_position(c2, [50.0, 0.0, 0.0]);
            let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
            let h = Hand { v: 2.0 * h_xy.v, a: 2.0 * h_xy.a, c: [h_xy.c[0] + 25.0, h_xy.c[1], h_xy.c[2]] };
            log.record_with_reopen(&place, "RotateXz90_Union_vnotch", &mut d, u, h);
        }
        // (b) Built on Plane::Xy, Linear Pattern along Z with spacing 200 and 2000 mm (centre error grows quadratically!)
        for &sp in &[200.0_f64, 2000.0] {
            let h_xy = hand_prism_bottom_chamfer(&vnotch, 20.0, s45);
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &vnotch, 20.0);
            let ch = chamfer_at(&mut d, ex, s45, &[[15.0, 0.0, 0.0]]);
            let p = d.pattern(ch, PatternKind::Linear { axis: Axis::Z, spacing: sp, count: 2 }).unwrap();
            d.set_whole_body(p, true);
            let h = Hand { v: 2.0 * h_xy.v, a: 2.0 * h_xy.a, c: [h_xy.c[0], h_xy.c[1], h_xy.c[2] + 0.5 * sp] };
            log.record_with_reopen(&place, &format!("LinearZ{sp:.0}_Xy_vnotch"), &mut d, p, h);
        }
        // (c) Built on Plane::Xy, MirrorKeepClear across Plane3::Xy at z = -20.0 (stays exact, flips n_z!)
        {
            let h_xy = hand_prism_bottom_chamfer(&vnotch, 20.0, s45);
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &vnotch, 20.0);
            let ch = chamfer_at(&mut d, ex, s45, &[[15.0, 0.0, 0.0]]);
            let m = d.mirror_with_mode(ch, Plane3::Xy, -20.0, true, true).unwrap();
            let h = Hand { v: 2.0 * h_xy.v, a: 2.0 * h_xy.a, c: [h_xy.c[0], h_xy.c[1], -20.0] };
            log.record_with_reopen(&place, "MirrorZ_m20_Xy_vnotch", &mut d, m, h);
        }
        // (d) Built on Plane::Xy, Union of two separated welded bodies along Z (second at z = +200.0)
        {
            let h_xy = hand_prism_bottom_chamfer(&vnotch, 20.0, s45);
            let mut d = Document::new();
            let ex1 = add_poly_extrude(&mut d, Plane::Xy, &vnotch, 20.0);
            let c1 = chamfer_at(&mut d, ex1, s45, &[[15.0, 0.0, 0.0]]);
            let ex2 = add_poly_extrude(&mut d, Plane::Xy, &vnotch, 20.0);
            let c2 = chamfer_at(&mut d, ex2, s45, &[[15.0, 0.0, 0.0]]);
            d.set_position(c2, [0.0, 0.0, 200.0]);
            let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
            let h = Hand { v: 2.0 * h_xy.v, a: 2.0 * h_xy.a, c: [h_xy.c[0], h_xy.c[1], h_xy.c[2] + 100.0] };
            log.record_with_reopen(&place, "UnionZ200_Xy_vnotch", &mut d, u, h);
        }
    }

    eprintln!(
        "[item4] tag={} total={} misses={}",
        tag(),
        log.total,
        log.misses
    );
    for line in &log.miss_lines {
        eprintln!("  MISS: {line}");
    }
}

// ============================================================================
// ITEM 5: A weld the measure does not see (adversarial probes)
// ============================================================================
#[test]
fn item5_unseen_welds() {
    let place = TempPlace::new("dw-item5");
    let mut log = RowLog::new("item5");
    let gaps = [-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5];

    // 1. Contact on BOTH rails at once:
    //    (a) 30 x 2 x 2 bar (both side faces have width 2.0 along the entire edge!)
    {
        let pts = vec![[0., 0.], [30., 0.], [30., 2.], [0., 2.]];
        for &gap in &gaps {
            let s = 2.0 + gap;
            let s_h = if gap > 0.0 && gap <= 5e-5 { 2.0 } else { s };
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &pts, 2.0);
            let ch = chamfer_at(&mut d, ex, s, &[[15.0, 0.0, 0.0]]);
            let h = hand_prism_bottom_chamfer(&pts, 2.0, s_h);
            log.record_with_reopen(&place, &format!("both_rails_bar_{gap:+.6}"), &mut d, ch, h);
        }
    }
    //    (b) Two notches at the SAME x=15 on BOTH rails (z=0 has V-notch to y=2; y=0 has V-notch to z=2)!
    //        Wait: at x in [11, 19], the two V-notches are orthogonal!
    //        Let's make both square notches at x in [12, 18]:
    //        y-notch removes x in [12,18], y in [2,8], z in [0,20];
    //        z-notch removes x in [12,18], y in [0,8], z in [2,20]!
    //        So for x in [12,18], only the bar y in [0,2], z in [0,2] remains!
    //        BOTH rails hit a square notch at x in [12, 18] simultaneously!
    {
        let pts_xy = vec![[0., 0.], [30., 0.], [30., 8.], [18., 8.], [18., 2.], [12., 2.], [12., 8.], [0., 8.]];
        for &gap in &gaps {
            let s = 2.0 + gap;
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &pts_xy, 20.0);
            // Cut x in [12, 18], z in [2, 22], y in [-1, 9]
            let cut_xz = vec![[12., -2.], [18., -2.], [18., -22.], [12., -22.]];
            let tool = add_poly_extrude(&mut d, Plane::Xz, &cut_xz, 10.0);
            d.set_position(tool, [0.0, -1.0, 0.0]);
            let stock_id = d.combine(CombineMode::Cut, &[ex, tool]).unwrap();
            let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]]);
            // Hand figure:
            // Left [0,12] and Right [18,30]: 12 x 8 x 20 with bottom chamfer s
            // Middle [12,18]: 6 x 2 x 2 with bottom chamfer s (Wait: if s > 2.0, bevel plane y+z=s cuts slightly PAST (2,0) and (0,2),
            // leaving only a tiny triangle in [12,18] where y+z >= s -> for y in [0,2], z in [0,2], region y+z >= s has area 0.5*(4-s)^2!)
            let h_side = hand_prism_bottom_chamfer(&[[0., 0.], [12., 0.], [12., 8.], [0., 8.]], 20.0, s);
            let s_mid = s;
            let (mv, ma_sides, mcy, mcz) = if s_mid <= 2.0 {
                let hm = hand_prism_bottom_chamfer(&[[12., 0.], [18., 0.], [18., 2.], [12., 2.]], 2.0, s_mid);
                // remove 2 end caps at x=12, x=18 (each area 4 - 0.5*s^2)
                (hm.v, hm.a - 2.0 * (4.0 - 0.5 * s_mid * s_mid), hm.c[1], hm.c[2])
            } else {
                // Remaining triangle in YZ: y <= 2, z <= 2, y+z >= s_mid -> leg L = 4 - s_mid
                let leg = 4.0 - s_mid;
                let tri = 0.5 * leg * leg;
                let v = 6.0 * tri;
                let perim = 2.0 * leg + SQRT_2 * leg;
                let cy = 2.0 - leg / 3.0;
                (v, 6.0 * perim, cy, cy)
            };
            let end_shared = if s_mid <= 2.0 { 4.0 - 0.5 * s_mid * s_mid } else { 0.5 * (4.0 - s_mid).powi(2) };
            let v = 2.0 * h_side.v + mv;
            let a = 2.0 * h_side.a + ma_sides - 2.0 * end_shared;
            let c = [
                15.0,
                (2.0 * h_side.v * h_side.c[1] + mv * mcy) / v,
                (2.0 * h_side.v * h_side.c[2] + mv * mcz) / v,
            ];
            log.record_with_reopen(&place, &format!("both_rails_same_x_{gap:+.6}"), &mut d, ch, Hand { v, a, c });
        }
    }

    // 2. Pocket floor vertex ON THE BEVEL FACE INTERIOR (y + z = 2 at y = 1.0, z = 1.0)!
    //    Include +0.0001 and +0.001 controls outside the weld band to verify hand formula & breakthrough!
    {
        let rect = vec![[0., 0.], [30., 0.], [30., 8.], [0., 8.]];
        for &gap in &[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5, 1e-4, 1e-3] {
            let s = 2.0 + gap;
            // (a) Blind pocket from top z=20 down to z=1.0, x in [12, 18], y in [1.0, 5.0]:
            //     Its floor edge (x in [12,18], y=1.0, z=1.0) touches y + z = 2.0 RIGHT IN THE MIDDLE OF THE BEVEL!
            {
                let mut d = Document::new();
                let ex = add_poly_extrude(&mut d, Plane::Xy, &rect, 20.0);
                let tool = add_poly_extrude(&mut d, Plane::Xy, &[[12., 1.], [18., 1.], [18., 5.], [12., 5.]], 22.0);
                d.set_position(tool, [0.0, 0.0, 1.0]);
                let stock_id = d.combine(CombineMode::Cut, &[ex, tool]).unwrap();
                let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]]);

                let h0 = hand_prism_bottom_chamfer(&rect, 20.0, s);
                // Pocket removes [12,18] x [1,5] x [1,20] (v=6*4*19=456), MINUS any overlap with bevel y+z <= s!
                // Overlap occurs when s > 2.0: region y >= 1, z >= 1, y+z <= s is triangle of leg (s - 2.0), length 6!
                let pv = 6.0 * 4.0 * 19.0;
                let pa_top = 6.0 * 4.0;
                let pa_bot = 6.0 * 4.0;
                let pa_walls = 2.0 * (6.0 + 4.0) * 19.0;
                let (ov_v, ov_cy, ov_cz, ov_a_adj) = if gap > 0.0 {
                    let g = gap;
                    let tri = 0.5 * g * g;
                    // Overlap removed from pocket -> added back to volume!
                    // Surface adjustment: bevel loses sqrt(2)*g*6, pocket wall y=1 loses g*6, pocket floor z=1 loses g*6,
                    // pocket x=12 & x=18 walls each lose tri!
                    (6.0 * tri, 1.0 + g / 3.0, 1.0 + g / 3.0, -6.0 * g * (2.0 + SQRT_2) - 2.0 * tri)
                } else {
                    (0.0, 1.0, 1.0, 0.0)
                };
                let nv = h0.v - pv + ov_v;
                let na = h0.a - pa_top + pa_bot + pa_walls + ov_a_adj;
                let nc = [
                    15.0,
                    (h0.v * h0.c[1] - pv * 3.0 + ov_v * ov_cy) / nv,
                    (h0.v * h0.c[2] - pv * 10.5 + ov_v * ov_cz) / nv,
                ];
                log.record_with_reopen(&place, &format!("pocket_floor_at_bevel_{gap:+.6}"), &mut d, ch, Hand { v: nv, a: na, c: nc });
            }

            // (b) Cross-bore TANGENT TO THE BEVEL FACE INTERIOR at (y=1, z=1)!
            //     Cylinder along X at (y=3, z=3), radius R = 2*sqrt(2) = 2.8284271247461903, cutting x in [0, 30] through rect 30x10x20!
            {
                let rect10 = vec![[0., 0.], [30., 0.], [30., 10.], [0., 10.]];
                let r_bore = 2.0 * SQRT_2;
                let mut d = Document::new();
                let ex = add_poly_extrude(&mut d, Plane::Xy, &rect10, 20.0);
                let cyl = d.add(ShapeKind::Cylinder);
                d.set_shape(cyl, Shape::Cylinder { radius: r_bore, height: 34.0 });
                d.set_rotation(cyl, [0.0, 0.0, 90.0]);
                d.set_position(cyl, [15.0, 3.0, 3.0]);
                let stock_id = d.combine(CombineMode::Cut, &[ex, cyl]).unwrap();
                let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]]);

                let h0 = hand_prism_bottom_chamfer(&rect10, 20.0, s);
                let bv = PI * r_bore * r_bore * 30.0;
                // Overlap between circle (y-3)^2+(z-3)^2 <= r^2 and halfspace y+z <= s:
                // Distance from (3,3) to line y+z=s is d_line = (6 - s) / sqrt(2) = r_bore - gap/sqrt(2)!
                let (ov_v, ov_cy, ov_cz, ov_a_adj) = if gap > 0.0 {
                    let d_line = (6.0 - s) / SQRT_2;
                    let half_ang = (d_line / r_bore).acos();
                    let seg_area = r_bore * r_bore * (half_ang - half_ang.sin() * half_ang.cos());
                    let chord = 2.0 * r_bore * half_ang.sin();
                    let arc = 2.0 * r_bore * half_ang;
                    let d_cent = 4.0 * r_bore * half_ang.sin().powi(3) / (3.0 * (2.0 * half_ang - (2.0 * half_ang).sin()));
                    // Centroid of segment is at distance d_cent from (3,3) along (-1/sqrt2, -1/sqrt2)
                    let cy = 3.0 - d_cent / SQRT_2;
                    // End caps x=0,30 lose 2*seg_area (Wait: bore already removed full circle, so bevel removes nothing extra from circle,
                    // meaning the circle's removed area on x=0,30 overlapped with bevel by seg_area -> add back 2*seg_area? No:
                    // h0 already subtracted bevel triangle 0.5*s^2 on x=0,30, and subtracting 2*pi*r^2 double-counts the overlap -> ADD 2*seg_area!
                    // And bevel face loses chord*30, bore wall loses arc*30!
                    (seg_area * 30.0, cy, cy, 2.0 * seg_area - chord * 30.0 - arc * 30.0)
                } else {
                    (0.0, 3.0, 3.0, 0.0)
                };
                let nv = h0.v - bv + ov_v;
                let na = h0.a - 2.0 * PI * r_bore * r_bore + 2.0 * PI * r_bore * 30.0 + ov_a_adj;
                let nc = [
                    15.0,
                    (h0.v * h0.c[1] - bv * 3.0 + ov_v * ov_cy) / nv,
                    (h0.v * h0.c[2] - bv * 3.0 + ov_v * ov_cz) / nv,
                ];
                log.record_with_reopen(&place, &format!("bore_tangent_bevel_{gap:+.6}"), &mut d, ch, Hand { v: nv, a: na, c: nc });
            }
        }
    }

    // 3. Contact EXACTLY AT THE END of the picked edge:
    //    (a) Right-end corner at (30, 2.0, 0) with slant from (30, 2) to (20, 6)
    //    (b) Left-end 5° oblique slant meeting (0, 0, 0) -> corner at (2/tan(5°), 2) = (22.86, 2)
    //        Wait: engineer tested slanted5..60! Let's test 3° oblique slant (slide = gap/sin(3°) = 19.1x gap!)
    //        AND a step right at the end (x=29..30 has y=2.0)!
    {
        let end_step = vec![[0., 0.], [30., 0.], [30., 2.], [29., 2.], [29., 6.], [0., 6.]];
        let slant3_x = 2.0 / 3.0_f64.to_radians().tan(); // 38.162 mm!
        let slant3 = vec![[0., 0.], [50., 0.], [50., 6.], [slant3_x, 2.]];
        for &gap in &gaps {
            let s = 2.0 + gap;
            {
                let mut d = Document::new();
                let ex = add_poly_extrude(&mut d, Plane::Xy, &end_step, 20.0);
                let ch = chamfer_at(&mut d, ex, s, &[[15.0, 0.0, 0.0]]);
                let h = hand_prism_bottom_chamfer(&end_step, 20.0, s);
                log.record_with_reopen(&place, &format!("end_step_1mm_{gap:+.6}"), &mut d, ch, h);
            }
            {
                let mut d = Document::new();
                let ex = add_poly_extrude(&mut d, Plane::Xy, &slant3, 20.0);
                let ch = chamfer_at(&mut d, ex, s, &[[25.0, 0.0, 0.0]]);
                let h = hand_prism_bottom_chamfer(&slant3, 20.0, s);
                log.record_with_reopen(&place, &format!("slanted_3deg_{gap:+.6}"), &mut d, ch, h);
            }
        }
    }

    // 4. Arc tangent to the rail FROM INSIDE THE FACE (convex bulge in a recessed notch tangent to y = 2.0 from y < 2?
    //    Wait: "an arc tangent to the rail from inside the face" = arc lies in y >= 2 (the face interior), tangent to y = 2!
    //    What about an arc lying in y in [2, 6] tangent to y = 2 from ABOVE (concave cutout in y >= 2, like a rounded-bottom slot),
    //    AND a convex arc on a pocket floor tangent to y = 2?
    //    We already tested a concave dip in item 3; let's test a SMALL-RADIUS semicircle cutout (r=1.5, centre (15, 3.5), tangent to y=2.0)
    //    AND a CONVEX arc tangent to y=2.0 from y in [0, 2] (a rounded lobe whose tip touches y=2.0 at x=15)!
    {
        let r = 1.5_f64;
        for &gap in &gaps {
            let s = 2.0 + gap;
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            // Slot in back edge: (30,6)->(16.5,6)->(16.5,3.5) -> semicircle arc through (15, 2.0) to (13.5, 3.5) -> (13.5,6)->(0,6)
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [30., 0.] },
                        Segment::Line { to: [30., 6.] },
                        Segment::Line { to: [16.5, 6.] },
                        Segment::Line { to: [16.5, 3.5] },
                        Segment::Arc { through: [15.0, 2.0], to: [13.5, 3.5] },
                        Segment::Line { to: [13.5, 6.] },
                        Segment::Line { to: [0., 6.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let ch = chamfer_at(&mut d, ex, s, &[[15.0, 0.0, 0.0]]);

            // Hand figure: rectangle 30x6 minus slot (rect [13.5,16.5]x[3.5,6] + semicircle r=1.5 below y=3.5)
            let base = hand_prism_bottom_chamfer(&[[0., 0.], [30., 0.], [30., 6.], [0., 6.]], 20.0, s);
            let slot_rect_v = 3.0 * 2.5 * 20.0;
            let slot_semi_a = 0.5 * PI * r * r;
            let slot_semi_v = slot_semi_a * 20.0;
            let slot_semi_cy = 3.5 - 4.0 * r / (3.0 * PI);
            let mut nv = base.v - slot_rect_v - slot_semi_v;
            // Area of slot: removes 2*(3*2.5 + slot_semi_a) from top/bottom, removes 3*20 from back wall, adds (2*2.5 + pi*r)*20
            let mut na = base.a - 2.0 * (7.5 + slot_semi_a) + (2.0 * 2.5 + PI * r - 3.0) * 20.0;
            let mut my = base.v * base.c[1] - slot_rect_v * 4.75 - slot_semi_v * slot_semi_cy;
            let mut mz = base.v * base.c[2] - (slot_rect_v + slot_semi_v) * 10.0;
            if gap > 0.0 {
                let half = (1.0 - gap / r).acos();
                for i in 0..512 {
                    let t = half * (i as f64 + 0.5) / 512.0;
                    let dt = half / 512.0;
                    let dy = r * t.sin() * dt;
                    let y = 2.0 + r * (1.0 - t.cos());
                    let strip = 2.0 * r * t.sin() * dy;
                    let dv = strip * (s - y);
                    nv += dv;
                    my += dv * y;
                    mz += dv * 0.5 * (s - y);
                    na -= (SQRT_2 - 1.0) * strip + 2.0 * r * (s - y) * dt;
                }
            }
            let h = Hand { v: nv, a: na, c: [15.0, my / nv, mz / nv] };
            log.record_with_reopen(&place, &format!("arc_slot_tangent_{gap:+.6}"), &mut d, ch, h);
        }
    }

    // 5. Spline edge (a Loft's side) near a contact!
    //    Loft between bottom sketch z=0: rectangle [0,30] x [0,6] (or notched?)
    //    and top sketch z=20: shifted/rotated or curved outline (e.g. an arc on the back edge so the side is a ruled/spline surface!)
    //    Let's build a Loft from z=0 rectangle [0,30]x[0,6] to z=20 trapezoid [0,30]x[0,2] -> wait: bottom face z=0 has width 6,
    //    top face z=20 has width 2! No, make z=0 have width 2 (rect [0,30]x[0,2]) and z=20 have a circle/ellipse or shifted rect [0,30]x[0,8]
    //    so bottom face z=0 has exact width 2.0 and meets a slanted/spline Loft face at y=2!
    {
        for &gap in &gaps {
            let s = 2.0 + gap;
            let s_h = if gap > 0.0 && gap <= 5e-5 { 2.0 } else { s };
            let mut d = Document::new();
            let s0 = d.add_sketch(Plane::Xy);
            d.sketch_add(s0, Outline::Rect { center: [15., 1.], size: [30., 2.] }).unwrap();
            let s1 = d.add_sketch(Plane::Xy);
            d.set_position(s1, [0., 0., 20.]);
            // Slightly twisted top quad so the back Loft face is a hyperbolic paraboloid (spline surface)!
            d.sketch_add(
                s1,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [30., 0.] },
                        Segment::Line { to: [30., 6.] },
                        Segment::Line { to: [0., 8.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let lf = d.loft(&[s0, s1]).unwrap();
            let ch = chamfer_at(&mut d, lf, s, &[[15.0, 0.0, 0.0]]);
            // Hand volume of bilinear Loft: for each x in [0,30], y_top(x) = 8 - 2*(x/30), y_bot = 2.
            // Cross-section at x is trapezoid in YZ: y in [0, 2 + (y_top(x)-2)*(z/20)], z in [0, 20].
            // Area(x) = 20 * (2 + y_top(x))/2 = 10 * (10 - x/15) = 100 - (2/3)*x.
            // Stock volume = int_0^30 (100 - 2x/3) dx = 3000 - 300 = 2700.0!
            // Chamfer cut along (0,0,0)-(30,0,0) of size s_h <= 2.0 lies wholly inside y <= 2 (where y <= y_back(x,z) since y_back >= 2!):
            // So cut volume = 30 * 0.5 * s_h^2 = 15 * s_h^2!
            let v_stock = 2700.0;
            let v_cut = 15.0 * s_h * s_h;
            let v = v_stock - v_cut;
            // Integrate stock area and centroid accurately with 1024-point Simpson over x in [0,30]:
            // Back surface r(u,v) = (x, 2 + (6 - x/15)*v, 20*v) for x in [0,30], v in [0,1].
            // r_x = (1, -v/15, 0), r_v = (0, 6 - x/15, 20).
            // |r_x x r_v| = |(-20v/15, -20, 6 - x/15)| = sqrt((4v/3)^2 + 400 + (6 - x/15)^2).
            let mut back_a = 0.0;
            let n = 256;
            for i in 0..=n {
                let x = 30.0 * i as f64 / n as f64;
                let wx = (30.0 / (3.0 * n as f64)) * if i == 0 || i == n { 1.0 } else if i % 2 == 0 { 2.0 } else { 4.0 };
                for j in 0..=n {
                    let vv = j as f64 / n as f64;
                    let wv = (1.0 / (3.0 * n as f64)) * if j == 0 || j == n { 1.0 } else if j % 2 == 0 { 2.0 } else { 4.0 };
                    let a_elem = ((4.0 * vv / 3.0).powi(2) + 400.0 + (6.0 - x / 15.0).powi(2)).sqrt();
                    back_a += wx * wv * a_elem;
                }
            }
            // Stock flat faces: bottom 30*2=60, top 30*(6+8)/2=210, front 30*20=600,
            // left x=0 trapezoid 20*(2+8)/2=100, right x=30 trapezoid 20*(2+6)/2=80.
            let a_stock = 60.0 + 210.0 + 600.0 + 100.0 + 80.0 + back_a;
            let a = a_stock + 30.0 * s_h * (SQRT_2 - 2.0) - s_h * s_h;
            // Centroid by exact integration over x in [0,30], z in [0,20]:
            // At (x,z), width W(x,z) = 2 + (6 - x/15)*(z/20).
            let mut mx = 0.0;
            let mut my = 0.0;
            let mut mz = 0.0;
            for i in 0..=n {
                let x = 30.0 * i as f64 / n as f64;
                let wx = (30.0 / (3.0 * n as f64)) * if i == 0 || i == n { 1.0 } else if i % 2 == 0 { 2.0 } else { 4.0 };
                for j in 0..=n {
                    let z = 20.0 * j as f64 / n as f64;
                    let wz = (20.0 / (3.0 * n as f64)) * if j == 0 || j == n { 1.0 } else if j % 2 == 0 { 2.0 } else { 4.0 };
                    let w = 2.0 + (6.0 - x / 15.0) * (z / 20.0);
                    mx += wx * wz * w * x;
                    my += wx * wz * (0.5 * w * w);
                    mz += wx * wz * w * z;
                }
            }
            let c = [
                (mx - v_cut * 15.0) / v,
                (my - v_cut * (s_h / 3.0)) / v,
                (mz - v_cut * (s_h / 3.0)) / v,
            ];
            log.record_with_reopen(&place, &format!("loft_spline_side_{gap:+.6}"), &mut d, ch, Hand { v, a, c });
        }
    }

    // 6. Far from origin & huge tolerance (10 km, 100 km, and 20 m huge part)
    {
        let trap_10k: Vec<[f64; 2]> = vec![[0., 0.], [30., 0.], [30., 6.], [20., 6.], [17., 2.], [13., 2.], [10., 6.], [0., 6.]];
        for &(label, shift, scale_xy, w, g_list) in &[
            ("far_10km", 1e7_f64, 1.0_f64, 2.0_f64, [-4.5e-5, -1e-5, 1e-5, 4.5e-5].as_slice()),
            ("huge_20m", 0.0_f64, 1000.0_f64, 2000.0_f64, [-4.5e-5, -1e-5, 1e-5, 4.5e-5].as_slice()),
        ] {
            let pts: Vec<[f64; 2]> = trap_10k.iter().map(|&[x, y]| [x * scale_xy, y * scale_xy]).collect();
            let h_ext = 20.0 * scale_xy;
            for &gap in g_list {
                let s = w + gap;
                let mut d = Document::new();
                let sk = d.add_sketch(Plane::Xy);
                if shift != 0.0 {
                    d.set_position(sk, [shift, 0.0, 0.0]);
                }
                let mut segs: Vec<Segment> = pts[1..].iter().map(|&to| Segment::Line { to }).collect();
                segs.push(Segment::Line { to: pts[0] });
                d.sketch_add(sk, Outline::Path { start: pts[0], segments: segs }).unwrap();
                let ex = d.extrude(sk, h_ext).unwrap();
                let ch = chamfer_at(&mut d, ex, s, &[[15.0 * scale_xy + shift, 0.0, 0.0]]);
                let mut h = hand_prism_bottom_chamfer(&pts, h_ext, s);
                h.c[0] += shift;
                log.record_with_reopen(&place, &format!("{label}_{gap:+.6}"), &mut d, ch, h);
            }
        }
    }

    eprintln!(
        "[item5] tag={} total={} misses={}",
        tag(),
        log.total,
        log.misses
    );
    for line in &log.miss_lines {
        eprintln!("  MISS: {line}");
    }
}
