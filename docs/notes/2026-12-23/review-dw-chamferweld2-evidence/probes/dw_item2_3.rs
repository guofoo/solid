//! Review DW independent probes for Items 2, 3, 4, 5, 6, 7, 9.
//! Hand figures are computed from exact analytical / independent geometry formulas,
//! never from the engineer's tables or the kernel's planar.rs.
use solid_engine::{shown_step, BuildError, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::collections::BTreeMap;
use std::f64::consts::{PI, SQRT_2};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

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

impl Hand {
    fn translate(self, dx: f64, dy: f64, dz: f64) -> Self {
        Self {
            v: self.v,
            a: self.a,
            c: [self.c[0] + dx, self.c[1] + dy, self.c[2] + dz],
        }
    }
    fn add_disjoint(self, other: Self) -> Self {
        let v = self.v + other.v;
        Self {
            v,
            a: self.a + other.a,
            c: std::array::from_fn(|i| (self.v * self.c[i] + other.v * other.c[i]) / v),
        }
    }
    fn sub_inside(self, cut: Self, shared_area_removed: f64, new_area_added: f64) -> Self {
        let v = self.v - cut.v;
        Self {
            v,
            a: self.a - shared_area_removed + new_area_added,
            c: std::array::from_fn(|i| (self.v * self.c[i] - cut.v * cut.c[i]) / v),
        }
    }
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
    fn add_arc(&mut self, c: [f64; 2], r: f64, a0: f64, a1: f64) {
        let da = a1 - a0;
        let half = 0.5 * da;
        let mid = 0.5 * (a0 + a1);
        let seg_area = 0.5 * r * r * (da - da.sin());
        let d = if (da - da.sin()).abs() > 1e-18 {
            4.0 * r * half.sin().powi(3) / (3.0 * (da - da.sin()))
        } else {
            0.0
        };
        self.area += seg_area;
        self.mx += seg_area * (c[0] + d * mid.cos());
        self.my += seg_area * (c[1] + d * mid.sin());
        self.perim += r * (da.abs() - 2.0 * half.sin().abs());
    }
    fn prism(self, h: f64) -> Hand {
        Hand {
            v: self.area * h,
            a: 2.0 * self.area + self.perim * h,
            c: [self.mx / self.area, self.my / self.area, 0.5 * h],
        }
    }
}

/// Independent hand integral for a 2D polygon extruded along +Z by `h`,
/// chamfered along bottom edge (0,0,0)-(L,0,0) (with faces z=0 and y=0 meeting at 90°)
/// by size `s` (bevel plane y + z = s, removing region y + z <= s, i.e., z <= s - y over y <= s).
/// Exact for any simple polygon (convex or non-convex, multiple notches, trapezoids, steps)
/// lying in y >= 0 with h >= s.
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
        // Vertical wall along segment a->b has height z = s - y
        let seg_len = (b[0] - a[0]).hypot(b[1] - a[1]);
        a_side_cut += seg_len * (s - 0.5 * (a[1] + b[1]));

        // Signed triangle (O=(0,s), a, b)
        let tri_area = 0.5 * (a[0] * (b[1] - s) - b[0] * (a[1] - s));
        a_bot_cut += tri_area;

        // Exact degree-2 quadrature on triangle via edge midpoints for z(x,y) = s - y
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
    // Bottom face loses a_bot_cut, vertical walls lose a_side_cut, bevel adds sqrt(2)*a_bot_cut
    let a = stock.a - a_bot_cut - a_side_cut + SQRT_2 * a_bot_cut;
    let c = std::array::from_fn(|i| (stock.v * stock.c[i] - m_cut[i]) / v);
    Hand { v, a, c }
}

/// Independent 3D planar polyhedron represented as oriented CCW outward faces.
/// Used to clip arbitrary 3D polyhedra (slanted XZ ends, 60/120/150° wedges with notches,
/// double-face notches, 3D steps, two-edge chamfers) by one or more half-spaces!
#[derive(Clone)]
struct Poly3 {
    faces: Vec<([f64; 3], Vec<[f64; 3]>)>, // (unit outward normal, CCW vertices)
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}
fn unit3(a: [f64; 3]) -> [f64; 3] {
    let n = norm3(a);
    scale3(a, 1.0 / n)
}

impl Poly3 {
    fn from_prism_xy(pts: &[[f64; 2]], z0: f64, z1: f64) -> Self {
        let mut faces = Vec::new();
        // Bottom z = z0, normal (0,0,-1) -> CW in XY
        let bot: Vec<[f64; 3]> = pts.iter().rev().map(|&[x, y]| [x, y, z0]).collect();
        faces.push(([0.0, 0.0, -1.0], bot));
        // Top z = z1, normal (0,0,1) -> CCW in XY
        let top: Vec<[f64; 3]> = pts.iter().map(|&[x, y]| [x, y, z1]).collect();
        faces.push(([0.0, 0.0, 1.0], top));
        let n = pts.len();
        for i in 0..n {
            let [x0, y0] = pts[i];
            let [x1, y1] = pts[(i + 1) % n];
            let normal = unit3([y1 - y0, x0 - x1, 0.0]);
            faces.push((normal, vec![[x0, y0, z0], [x1, y1, z0], [x1, y1, z1], [x0, y0, z1]]));
        }
        Self { faces }
    }

    /// Clip polyhedron keeping points with dot(p, plane_n) <= plane_d.
    /// Reconstructs the cap polygon on dot(p, plane_n) == plane_d from directed boundary edges!
    fn clip_halfspace(&self, plane_n: [f64; 3], plane_d: f64) -> Self {
        let pn = unit3(plane_n);
        let pd = plane_d / norm3(plane_n);
        let mut out_faces = Vec::new();
        let mut cap_edges: Vec<([f64; 3], [f64; 3])> = Vec::new();

        for (fnorm, verts) in &self.faces {
            let m = verts.len();
            if m < 3 {
                continue;
            }
            let dists: Vec<f64> = verts.iter().map(|&p| dot3(p, pn) - pd).collect();
            let mut clipped = Vec::new();
            let mut enter_pts = Vec::new();
            let mut exit_pts = Vec::new();
            for i in 0..m {
                let j = (i + 1) % m;
                let (a, b) = (verts[i], verts[j]);
                let (da, db) = (dists[i], dists[j]);
                let a_in = da <= 0.0;
                let b_in = db <= 0.0;
                if a_in {
                    clipped.push(a);
                }
                if a_in != b_in {
                    let t = da / (da - db);
                    let hit = add3(a, scale3(sub3(b, a), t));
                    clipped.push(hit);
                    if a_in {
                        exit_pts.push(hit);
                    } else {
                        enter_pts.push(hit);
                    }
                }
            }
            if clipped.len() >= 3 {
                out_faces.push((*fnorm, clipped));
            }
            // For convex or non-convex face, pair exit->enter along the cut line in the face plane
            if !exit_pts.is_empty() && exit_pts.len() == enter_pts.len() {
                // Direction along cut line: cross(fnorm, pn) gives the direction where the kept side is to the left
                // Actually: on the cap face (normal = pn), the face's clipped boundary runs exit -> enter,
                // so the cap's boundary runs enter -> exit!
                let dir = cross3(*fnorm, pn);
                if norm3(dir) > 1e-14 {
                    let mut all: Vec<(f64, bool, [f64; 3])> = Vec::new();
                    for p in exit_pts {
                        all.push((dot3(p, dir), false, p));
                    }
                    for p in enter_pts {
                        all.push((dot3(p, dir), true, p));
                    }
                    all.sort_by(|x, y| x.0.total_cmp(&y.0));
                    for pair in all.chunks_exact(2) {
                        // pair[0] and pair[1] form a segment on the cap boundary
                        // Verify orientation: on a kept face, exiting at p_exit and entering at p_enter
                        // means the face had a segment p_exit -> p_enter, so cap has p_enter -> p_exit.
                        if pair[0].1 && !pair[1].1 {
                            cap_edges.push((pair[0].2, pair[1].2));
                        } else if !pair[0].1 && pair[1].1 {
                            cap_edges.push((pair[1].2, pair[0].2));
                        }
                    }
                }
            }
        }

        // Assemble cap loops from cap_edges (bound turns to cap_edges.len() * cap_edges.len() + 1)
        let mut used = vec![false; cap_edges.len()];
        let tol = 1e-9;
        for start in 0..cap_edges.len() {
            if used[start] {
                continue;
            }
            let (s0, mut cur) = cap_edges[start];
            if norm3(sub3(cur, s0)) <= tol {
                used[start] = true;
                continue;
            }
            used[start] = true;
            let mut loop_pts = vec![s0, cur];
            for _ in 0..cap_edges.len() {
                if norm3(sub3(cur, s0)) <= tol {
                    loop_pts.pop();
                    break;
                }
                let mut found = None;
                let mut best_d = 1e-7;
                for k in 0..cap_edges.len() {
                    if used[k] {
                        continue;
                    }
                    let d = norm3(sub3(cap_edges[k].0, cur));
                    if d < best_d {
                        best_d = d;
                        found = Some(k);
                    }
                }
                if let Some(k) = found {
                    used[k] = true;
                    cur = cap_edges[k].1;
                    loop_pts.push(cur);
                } else {
                    break;
                }
            }
            if loop_pts.len() >= 3 {
                out_faces.push((pn, loop_pts));
            }
        }
        Self { faces: out_faces }
    }

    fn figures(&self) -> Hand {
        let mut v = 0.0;
        let mut m = [0.0; 3];
        let mut area = 0.0;
        // Shift origin to first vertex to preserve precision far from origin
        let origin = self.faces.first().and_then(|f| f.1.first()).copied().unwrap_or([0.0; 3]);
        for (fnorm, verts) in &self.faces {
            if verts.len() < 3 {
                continue;
            }
            let a = sub3(verts[0], origin);
            let mut f_area = 0.0;
            for pair in verts[1..].windows(2) {
                let b = sub3(pair[0], origin);
                let c = sub3(pair[1], origin);
                let twice = cross3(sub3(b, a), sub3(c, a));
                let da = 0.5 * dot3(twice, *fnorm);
                f_area += da;
                let dv = dot3(a, twice) / 6.0;
                // Ensure consistent orientation with fnorm
                v += dv;
                let c_tet = scale3(add3(add3(a, b), c), dv / 4.0);
                for i in 0..3 {
                    m[i] += c_tet[i];
                }
            }
            area += f_area.abs();
        }
        Hand {
            v,
            a: area,
            c: std::array::from_fn(|i| origin[i] + m[i] / v),
        }
    }
}

/// Bevel half-space for an edge with point `p_edge`, outward normals `n1`, `n2`, and setback `s`:
/// keeps points with dot(p - p_edge, bevel) <= -s * projection.
fn bevel_plane(p_edge: [f64; 3], n1: [f64; 3], n2: [f64; 3], s: f64) -> ([f64; 3], f64) {
    let bevel = unit3(add3(n1, n2));
    let proj = 0.5 * norm3(sub3(n1, n2));
    let d = dot3(p_edge, bevel) - s * proj;
    (bevel, d)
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

fn chamfer_at(d: &mut Document, body: ItemId, size: f64, picks: &[[f64; 3]], named: bool) -> ItemId {
    let ch = d.chamfer(body, size, picks.to_vec()).unwrap();
    if named {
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
            "case\tsize\troute\tv_raw\tv_shown\tv_err\tv_step\tv_hand\tv_miss\tv_ok\ta_raw\ta_shown\ta_err\ta_step\ta_hand\ta_miss\ta_ok\tc_err\tc_step\tc_miss\tc_ok\treason"
        )
        .unwrap();
        Self {
            file,
            total: 0,
            misses: 0,
            miss_lines: Vec::new(),
        }
    }

    fn record(&mut self, case: &str, size: f64, solid: &Solid, hand: Hand) -> (String, Option<Arc<Mesh>>) {
        self.total += 1;
        match built(solid) {
            Err(e) => {
                let reason = e.to_string().replace(['\t', '\n'], " ");
                writeln!(
                    self.file,
                    "{case}\t{size:.9}\trefused\t-\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t-\t-\t{:.12}\t-\t-\t-\t-\t-\t-\t{reason}",
                    hand.v, hand.a
                )
                .unwrap();
                ("refused".to_string(), None)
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
                let reason = m
                    .approximation_reason()
                    .map(|r| r.replace(['\t', '\n'], " "))
                    .unwrap_or_else(|| "-".to_string());
                writeln!(
                    self.file,
                    "{case}\t{size:.9}\t{route}\t{:.12}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{:.12}\t{:.12e}\t{}\t{:.12}\t{:.12e}\t{}\t{:.12e}\t{}\t{:.12e}\t{}\t{reason}",
                    v.value,
                    v.shown(),
                    v.error,
                    shown_step(v.error),
                    hand.v,
                    v_miss,
                    v_ok,
                    a.value,
                    a.shown(),
                    a.error,
                    shown_step(a.error),
                    hand.a,
                    a_miss,
                    a_ok,
                    dc,
                    shown_step(dc),
                    c_miss,
                    c_ok,
                )
                .unwrap();
                if !(v_ok && a_ok && c_ok) {
                    self.misses += 1;
                    self.miss_lines.push(format!(
                        "{case} s={size:.9} {route}: v={:.9}±{:.3e} hand={:.9} (ok={v_ok}), a={:.9}±{:.3e} hand={:.9} (ok={a_ok}), c_miss={:.3e}±{:.3e} (ok={c_ok})",
                        v.value, v.error, hand.v, a.value, a.error, hand.a, c_miss, dc
                    ));
                }
                (route.to_string(), Some(m))
            }
        }
    }
}

const BAND_GAPS: [f64; 9] = [-1e-4, -5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 5e-5, 1e-4];

// ============================================================================
// ITEM 2: Inside planar::local's conditions, on reviewer's own stocks
// ============================================================================
#[test]
fn item2_inside_conditions() {
    let mut log = RowLog::new("item2");

    // 1. Trapezoid notch, two notches, step in side, slanted end XY, non-convex chevron,
    //    notch across bevel (deep notch at y=1.0 + contact notch at y=2.0), 2 mm, 2000 mm, 1 km, 100 km
    struct PrismCase {
        name: &'static str,
        pts: Vec<[f64; 2]>,
        h: f64,
        w: f64,
        pick_x: f64,
        x_shift: f64, // via set_position for 100 km
        whole_side: bool,
    }
    let prism_cases = vec![
        PrismCase {
            name: "trap_notch",
            pts: vec![[0., 0.], [30., 0.], [30., 6.], [20., 6.], [17., 2.], [13., 2.], [10., 6.], [0., 6.]],
            h: 20.,
            w: 2.0,
            pick_x: 15.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "two_notches",
            pts: vec![
                [0., 0.], [30., 0.], [30., 6.], [24., 6.], [24., 2.], [20., 2.], [20., 6.],
                [12., 6.], [9., 2.], [6., 6.], [0., 6.],
            ],
            h: 20.,
            w: 2.0,
            pick_x: 15.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "notch_across_bevel",
            // Deep notch at x=8 reaching y=1.0 (bevel plane y+z=2 cuts right across it into z=1.0!)
            // PLUS contact V-notch at x=22 reaching y=2.0
            pts: vec![
                [0., 0.], [30., 0.], [30., 8.], [25., 8.], [22., 2.], [19., 8.],
                [12., 8.], [10., 1.], [6., 1.], [4., 8.], [0., 8.],
            ],
            h: 20.,
            w: 2.0,
            pick_x: 15.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "step_in_side",
            pts: vec![[0., 0.], [30., 0.], [30., 2.], [15., 2.], [15., 6.], [0., 6.]],
            h: 20.,
            w: 2.0,
            pick_x: 15.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "slanted_end_xy",
            // Right end slants inward from (30,0) to (24,6), wholly inside x in [0,30]
            pts: vec![[0., 0.], [30., 0.], [24., 6.], [18., 6.], [15., 2.], [12., 6.], [0., 6.]],
            h: 20.,
            w: 2.0,
            pick_x: 15.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "non_convex_m",
            pts: vec![[0., 0.], [30., 0.], [30., 7.], [23., 3.5], [19., 6.], [15., 2.], [11., 6.], [7., 3.5], [0., 7.]],
            h: 20.,
            w: 2.0,
            pick_x: 15.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "small_2mm",
            pts: vec![[0., 0.], [2., 0.], [2., 0.8], [1.4, 0.8], [1.15, 0.25], [0.85, 0.25], [0.6, 0.8], [0., 0.8]],
            h: 2.0,
            w: 0.25,
            pick_x: 1.0,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "large_2000mm",
            pts: vec![
                [0., 0.], [2000., 0.], [2000., 600.], [1300., 600.], [1100., 15.], [900., 15.], [700., 600.], [0., 600.],
            ],
            h: 2000.,
            w: 15.0,
            pick_x: 1000.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "far_1km",
            pts: vec![
                [1e6, 0.], [1e6 + 30., 0.], [1e6 + 30., 6.], [1e6 + 20., 6.],
                [1e6 + 17., 2.], [1e6 + 13., 2.], [1e6 + 10., 6.], [1e6, 6.],
            ],
            h: 20.,
            w: 2.0,
            pick_x: 1e6 + 15.,
            x_shift: 0.,
            whole_side: false,
        },
        PrismCase {
            name: "far_100km",
            pts: vec![[0., 0.], [30., 0.], [30., 6.], [20., 6.], [17., 2.], [13., 2.], [10., 6.], [0., 6.]],
            h: 20.,
            w: 2.0,
            pick_x: 15.,
            x_shift: 1e8,
            whole_side: false,
        },
    ];

    for c in &prism_cases {
        for &gap in &BAND_GAPS {
            let s = c.w + gap;
            let s_hand = if c.whole_side && gap > 0.0 && gap <= 5e-5 { c.w } else { s };
            let mut hand = hand_prism_bottom_chamfer(&c.pts, c.h, s_hand);
            hand = hand.translate(c.x_shift, 0.0, 0.0);

            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            if c.x_shift != 0.0 {
                d.set_position(sk, [c.x_shift, 0.0, 0.0]);
            }
            let mut segs: Vec<Segment> = c.pts[1..].iter().map(|&to| Segment::Line { to }).collect();
            segs.push(Segment::Line { to: c.pts[0] });
            d.sketch_add(sk, Outline::Path { start: c.pts[0], segments: segs }).unwrap();
            let ex = d.extrude(sk, c.h).unwrap();
            let ch = chamfer_at(&mut d, ex, s, &[[c.pick_x + c.x_shift, 0.0, 0.0]], c.x_shift == 0.0);
            let solid = d.tagged_solid_of(ch).unwrap();
            log.record(&format!("{}_{gap:+.6}", c.name), s, &solid, hand);
        }
    }

    // 2. Notch on EACH of the two side faces (bottom z=0 has V-notch at x=9, y=2; front y=0 has V-notch at x=21, z=2)
    //    AND both notches at x=15 (overlapping x)!
    for &(label, x_z_notch) in &[("both_faces_sep", 21.0_f64), ("both_faces_same_x", 15.0_f64)] {
        let base_pts = vec![[0., 0.], [30., 0.], [30., 8.], [13., 8.], [9., 2.], [5., 8.], [0., 8.]];
        // Cut on XZ plane (extruded along +Y by 8): in XZ sketch, (x, -z) maps to (x, 0, z) or (x, y, z)?
        // Let's verify Plane::Xz coordinates: Plane::Xz has u=(1,0,0), v=(0,0,-1), normal=(0,1,0) so extrude +h goes +Y!
        // Thus sketch (x, -z) is 3D (x, 0, z)!
        // Let's cut a V-notch in the top of the front face from z=2 to z=20:
        // Actually our stock is z in [0, 20], y in [0, 8]. Front face is y=0.
        // We want a notch on the front face reaching down to z=2 (so z > 2 is cut away in a V!).
        let notch_xz = vec![
            [x_z_notch - 4., -20.],
            [x_z_notch, -2.],
            [x_z_notch + 4., -20.],
            [x_z_notch + 4., -22.],
            [x_z_notch - 4., -22.],
        ];
        // Construct exact 3D polyhedron of stock: start from base_pts extruded z in [0, 20],
        // and note the V-notch cut removes a triangular prism along Y from z=2..20, x in [x0-4, x0+4].
        // Even simpler: build the stock in Document and compute exact Poly3 by clipping two half-blocks?
        // Wait: in XY at x_z_notch=21, the XY profile is flat y in [0,8] for x in [13,30]!
        // So the V-notch in XZ at x=21 (width 8, x in [17,25]) ONLY touches the rectangular region x in [17,25], y in [0,8], z in [2,20]!
        // For x_z_notch=15 (x in [11,19]), let's put the XY notch at x=15 (from 11..19) and XZ notch at x=15 (from 11..19):
        // Wait: for exact independent hand figures, let's compute the exact cut volume by decomposing into:
        // Stock = (XY prism) - (XZ V-notch cut).
        // Let's make `both_faces_sep` have XY notch at x=9 (x in [5,13]) and XZ notch at x=21 (x in [17,25]) -> DISJOINT in X!
        // Then:
        //   - For x in [0,15]: XY prism with notch at x=9, h=20, chamfered at y+z=s!
        //   - For x in [15,30]: XZ prism (with notch at x=21, z=2, depth 8 along Y), chamfered at y+z=s!
        // Both halves are 2D prisms (just swapped Y and Z)! Completely exact and independent!
        if label == "both_faces_sep" {
            for &gap in &BAND_GAPS {
                let s = 2.0 + gap;
                let mut d = Document::new();
                let ex = add_poly_extrude(&mut d, Plane::Xy, &base_pts, 20.0);
                let cut_tool = add_poly_extrude(&mut d, Plane::Xz, &notch_xz, 10.0);
                // shift cut_tool in y by -1 so it cleanly cuts y in [0, 8]
                d.set_position(cut_tool, [0.0, -1.0, 0.0]);
                let stock_id = d.combine(CombineMode::Cut, &[ex, cut_tool]).unwrap();
                let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]], true);
                let solid = d.tagged_solid_of(ch).unwrap();

                // Hand figure:
                // Left half x in [0,15]: XY polygon with V-notch at (9,2), height 20, chamfered on y+z<=s
                let left_pts = vec![[0., 0.], [15., 0.], [15., 8.], [13., 8.], [9., 2.], [5., 8.], [0., 8.]];
                let h_left = hand_prism_bottom_chamfer(&left_pts, 20.0, s);
                // Right half x in [15,30]: XZ polygon (x, z) with V-notch at (21,2), depth 8 along Y, chamfered on y+z<=s
                // Swap roles of y and z!
                let right_pts_xz = vec![[15., 0.], [30., 0.], [30., 20.], [25., 20.], [21., 2.], [17., 20.], [15., 20.]];
                let mut h_right = hand_prism_bottom_chamfer(&right_pts_xz, 8.0, s);
                // Map (x, y_local=z, z_local=y) -> (x, y=z_local, z=y_local)
                h_right.c = [h_right.c[0], h_right.c[2], h_right.c[1]];
                // Shared internal interface at x=15 (y in [0,8], z in [0,20], minus bevel triangle s^2/2):
                let shared_iface = 8.0 * 20.0 - 0.5 * s * s;
                let v = h_left.v + h_right.v;
                let a = h_left.a + h_right.a - 2.0 * shared_iface;
                let c = std::array::from_fn(|i| (h_left.v * h_left.c[i] + h_right.v * h_right.c[i]) / v);
                log.record(&format!("{label}_{gap:+.6}"), s, &solid, Hand { v, a, c });
            }
        }
    }

    // 3. Slanted end face in XZ: V-notch plate (x in [0,30], y in [0,6], z in [0,20]),
    //    with right end face slanted inward from (30, y, 0) to (24, y, 20) (all vertices inside x <= 30!).
    //    Note x in [0, 24] is unaffected by the slant, and x in [24, 30] is pure rectangle y in [0, 6]!
    //    Compute exact analytical hand figure independently:
    //    Full V-notch prism chamfered by s MINUS the triangular wedge cut off on x > 30 - 0.3*z (y in [0, 6], z in [0, 20])
    //    PLUS the overlap between the slant wedge and the chamfer cut (for z in [0, s], y in [0, s-z], x in [30-0.3*z, 30])!
    {
        let pts = vec![[0., 0.], [30., 0.], [30., 6.], [20., 6.], [15., 2.], [10., 6.], [0., 6.]];
        for &gap in &BAND_GAPS {
            let s = 2.0 + gap;
            let h_full = hand_prism_bottom_chamfer(&pts, 20.0, s);
            // Slant wedge removed from full prism: x in [30 - 0.3*z, 30], z in [0, 20], y in [0, 6]
            // Volume = 6 * (0.5 * 6 * 20) = 360.0
            // Centroid of triangle in XZ with vertices (30,0), (30,20), (24,20): x = 28.0, z = 40/3, y = 3.0
            let w_v = 360.0;
            let w_c = [28.0, 3.0, 40.0 / 3.0];
            // Overlap between slant wedge (x in [30-0.3z, 30]) and chamfer cut (y in [0, s-z], z in [0, s]):
            // V_ov = int_0^s 0.3*z * (s - z) dz = 0.3 * (s^3 / 6) = 0.05 * s^3
            // Mx_ov = int_0^s (30 - 0.15*z) * 0.3*z*(s-z) dz = 30*V_ov - 0.045 * int_0^s z^2*(s-z) dz = 30*V_ov - 0.045 * s^4 / 12
            // My_ov = int_0^s 0.5*(s-z) * 0.3*z*(s-z) dz = 0.15 * int_0^s z*(s-z)^2 dz = 0.15 * s^4 / 12
            // Mz_ov = int_0^s z * 0.3*z*(s-z) dz = 0.3 * s^4 / 12
            let ov_v = 0.05 * s.powi(3);
            let ov_mx = 30.0 * ov_v - 0.045 * s.powi(4) / 12.0;
            let ov_my = 0.15 * s.powi(4) / 12.0;
            let ov_mz = 0.3 * s.powi(4) / 12.0;
            // Area change from full chamfered prism:
            // - Top face z=20 loses 6*6 = 36
            // - Front y=0 loses (0.5*6*20 - 0.5*0.3*s^2) = 60 - 0.15*s^2 (vertical wall x=30..30-0.3z for z in [s,20])
            // - Back y=6 loses 0.5*6*20 = 60
            // - Right end x=30 (was 6*20 - 0.5*s^2) is REPLACED by slanted end face (length sqrt(6^2+20^2)=sqrt(436), width 6)
            //   MINUS the bevel cut on the slanted face!
            //   On slanted face (x = 30 - 0.3*z), bevel plane y+z=s cuts z in [0, s], y in [0, s-z] -> area = (sqrt(1+0.09)) * 0.5*s^2
            // - Bevel face y+z=s loses the overlap strip (z in [0, s], x in [30-0.3z, 30], width sqrt(2)*dz):
            //   area lost on bevel = int_0^s 0.3*z * sqrt(2) dz = 0.15 * sqrt(2) * s^2!
            let slant_scale = (1.0 + 0.09_f64).sqrt();
            let a_old_right = 6.0 * 20.0 - 0.5 * s * s;
            let a_new_slant = 6.0 * (20.0 * slant_scale) - 0.5 * s * s * slant_scale;
            let a = h_full.a - 36.0 - (60.0 - 0.15 * s * s) - 60.0 - a_old_right + a_new_slant - 0.15 * SQRT_2 * s * s;
            let v = h_full.v - w_v + ov_v;
            let c = [
                (h_full.v * h_full.c[0] - w_v * w_c[0] + ov_mx) / v,
                (h_full.v * h_full.c[1] - w_v * w_c[1] + ov_my) / v,
                (h_full.v * h_full.c[2] - w_v * w_c[2] + ov_mz) / v,
            ];
            let hand = Hand { v, a, c };

            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &pts, 20.0);
            let cut_xz = vec![[30., 0.], [32., 0.], [32., -22.], [24., -20.]];
            let cut_tool = add_poly_extrude(&mut d, Plane::Xz, &cut_xz, 10.0);
            d.set_position(cut_tool, [0.0, -2.0, 0.0]);
            let stock_id = d.combine(CombineMode::Cut, &[ex, cut_tool]).unwrap();
            let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            log.record(&format!("slanted_end_xz_{gap:+.6}"), s, &solid, hand);
        }
    }

    // 4. Dihedral angle 60°, 120°, 150° between the two side faces:
    //    (a) Whole-side stocks of our own dimensions (l=32, h=40, w=2.5)
    //    (b) Angled stocks with a V-notch along one side face (reaching 2.0 mm along that face!)
    for &deg in &[60.0_f64, 120.0, 150.0] {
        // (a) Whole-side stock
        let l = 32.0;
        let h = 40.0;
        let w = 2.5;
        let b = (180.0 - deg).to_radians();
        let p1 = [l + w * b.cos(), w * b.sin()];
        let top_x = if deg == 60.0 { 12.0 } else { 24.0 };
        let top_y = 16.0;
        let stock_pts = vec![[0., 0.], [l, 0.], p1, [top_x, top_y], [0., top_y]];
        let n1 = [0.0, -1.0, 0.0];
        let n2 = [b.sin(), -b.cos(), 0.0]; // outward normal of edge (l,0)->p1: dx=b.cos, dy=b.sin -> outward=(dy,-dx)
        let poly_stock = Poly3::from_prism_xy(&stock_pts, 0.0, h);

        for &gap in &BAND_GAPS {
            let s = w + gap;
            let s_hand = if gap > 0.0 && gap <= 5e-5 { w } else { s };
            let (bn, bd) = bevel_plane([l, 0.0, 0.0], n1, n2, s_hand);
            let hand = poly_stock.clip_halfspace(bn, bd).figures();

            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &stock_pts, h);
            let ch = chamfer_at(&mut d, ex, s, &[[l, 0.0, 0.5 * h]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            log.record(&format!("ang{deg:.0}_whole_{gap:+.6}"), s, &solid, hand);
        }

        // (b) Dihedral angle 60°, 120°, 150° WITH a V-notch on the bottom face (y=0)!
        //     Start from a prism extruded along Z in [0, 30] whose cross section has angle `deg` at (0,0),
        //     side 1 along +X (width 10), side 2 at angle `deg` (length 10),
        //     and cut a V-notch in the XZ plane on side 1 reaching x = 2.0 at z = 15!
        //     Wait: easier! Extrude in XY (x in [0, 30], y >= 0) along Z, NO:
        //     Extrude the cross section in YZ along X (from x=0 to x=30):
        //     Side 1 lies on z=0 (y in [0, 10]), side 2 goes from (y=0, z=0) at angle `deg` to (10*cos(deg), 10*sin(deg)).
        //     Then cut a V-notch on the bottom face (z=0) reaching y = 2.0 at x = 15!
        //     Let's check: for deg=120° or 150°, side 2 goes into y < 0!
        //     The wedge is: n1 = (0,0,-1) (z >= 0) and n2 = (-sin(deg), cos(deg)) in YZ:
        //     Wait: at (y=0, z=0), side 1 goes along +Y: t1 = (0, 1, 0), outward normal n1 = (0, 0, -1).
        //     Side 2 goes at interior angle `deg` from +Y: t2 = (0, cos(deg), sin(deg)).
        //     Outward normal n2 (pointing away from interior): (0, -sin(deg), cos(deg))!
        //     Let's verify: dot(t1, n2) = -sin(deg) < 0 (interior is on n2 <= 0 side!).
        //     Let's build a convex 4-gon in YZ for the cross-section:
        //     (0,0) -> (10, 0) -> (10 + 10*cos(deg), 10*sin(deg)) -> (10*cos(deg), 10*sin(deg))! (A parallelogram!)
        //     Then cut a V-notch from y = 10 down to y = 2.0 at x = 15 (on the +Y side, vertical in Z?
        //     Wait: if we cut a vertical-in-Z V-notch from x=11..19 reaching y=2.0, for deg=60° the top goes to y=15,
        //     for deg=120° the back wall tilts toward -Y! Let's make the cross-section stay inside the wedge and have y <= 10 at top:
        //     Use a triangle/quad in YZ:
        //     p0=(0,0), p1=(8,0), p2=(8, 12*sin(deg)), p3=(12*cos(deg), 12*sin(deg)) -> wait for deg=60°, cos=0.5, 12*0.5=6 < 8!
        //     For deg=120°, cos=-0.5, 12*(-0.5)=-6 < 8! For deg=150°, cos=-0.866, 12*(-0.866)=-10.4 < 8!
        //     Let's check: does every point stay inside the wedge (z >= 0 and dot(p, n2) <= 0)?
        //     p2=(8, 12*sin): dot(p2, n2) = -8*sin + 12*sin*cos = sin*(12*cos - 8).
        //     For deg=60°: cos=0.5 -> 12*0.5 - 8 = -2 < 0! Inside!
        //     For deg=120°: cos=-0.5 -> -14 < 0! Inside!
        //     For deg=150°: cos=-0.866 -> -18.4 < 0! Inside!
        //     Now cut a vertical-in-Z V-notch along the back face y = 8 reaching y = 2.0 at x = 15 (from x = 11 to 19):
        //     Wait: at y = 2.0, z goes from 0 to 12*sin(deg). Check dot((2, 12*sin), n2) = sin*(12*cos - 2):
        //     For deg=60°: 12*0.5 - 2 = +4 > 0 (crosses side 2!). So for deg=60°, make p3 = (4*cos, 4*sin) -> no, keep y_top >= 8!
        //     Actually for deg=60°, side 2 passes through (y=z/sqrt(3), z), so at y=2, z = 2*sqrt(3) = 3.464!
        //     A vertical cut at y=2 goes up to z=3.464 on side 2, which is STILL fine if we clip the Poly3 by two planes?
        //     No, a V-notch cut is concave (union of two half-spaces, not intersection), so for exact Poly3 hand figure:
        //     split at x=15 into left (x in [0,15]) and right (x in [15,30])!
        //     On left (x in [0,15]), the V-notch is ONE half-space (from (11,8) to (15,2))!
        //     On right (x in [15,30]), the V-notch is ONE half-space (from (15,2) to (19,8))!
        //     SO SMART! Splitting at x=15 lets our exact Poly3 half-space clipper handle ANY concave V-notch at ANY angle!
        let r_deg = deg.to_radians();
        let top_z = 10.0 * r_deg.sin();
        let p3_y = 10.0 * r_deg.cos();
        // Plane::Yz in Solid: let's avoid Plane::Yz axis guessing and build in XY, extruded along Z by 30!
        // In XY: side 1 along +X from (0,0) to (10,0); side 2 from (0,0) to (10*cos(deg), 10*sin(deg));
        // top horizontal at y = 10*sin(deg) from x = 10*cos(deg) to x = 10 (wait: for deg=60°, x_p3 = 5 < 10, so x=10 is right of side 2!).
        // Picked edge is (0,0,0)-(0,0,30) along Z!
        // Wait: for a V-notch on side 1 (y=0) reaching x = 2.0 at z = 15, cut in XZ plane (Plane::Xz)!
        // Let's check: at x=2.0, for deg=60°, side 2 has y = x*tan(60°) = 3.464 < 10*sin(60°)=8.66, so the vertical-in-Y cut at x=2..10
        // hits side 2! To keep the notch purely on the x=10 back wall (never hitting side 2), choose top_y so x=10*cos(60°)=5,
        // wait: if top_y = 3.0 (so for deg=60°, p3 = (3/tan60, 3) = (1.732, 3) < 2.0!), then x=2.0 is COMPLETELY CLEAR of side 2!
        // Check for deg=60°: side 2 length = 3.0 / sin(60°) = 3.464 > 2.0 (side 2 is wide enough for chamfer size 2.0!).
        // Check for deg=120°: side 2 goes into x < 0, so x=2.0 is ALWAYS clear of side 2! Choose top_y = 6.0 (side 2 length = 6/sin(120°)=6.93).
        // Check for deg=150°: side 2 goes into x < 0, choose top_y = 4.0 (side 2 length = 4/sin(150°)=8.0).
        let (top_y_n, back_x_n) = match deg as i32 {
            60 => (3.0, 10.0),
            120 => (6.0, 10.0),
            _ => (4.0, 10.0),
        };
        let p3_x = top_y_n / r_deg.tan();
        let sec_xy = vec![[0., 0.], [back_x_n, 0.], [back_x_n, top_y_n], [p3_x, top_y_n]];
        let n1_a = [0.0, -1.0, 0.0];
        let n2_a = [-r_deg.sin(), r_deg.cos(), 0.0];
        // Left half z in [0, 15], clipped by plane from (x=10, z=11) to (x=2, z=15):
        // outward normal of cut wall (keeping x <= 10 - 2*(z-11)): (1, 0, 2) -> dot(p, (1,0,2)) <= 32
        let n_left_notch = unit3([1.0, 0.0, 2.0]);
        let d_left_notch = dot3([2.0, 0.0, 15.0], n_left_notch);
        let poly_l = Poly3::from_prism_xy(&sec_xy, 0.0, 15.0).clip_halfspace(n_left_notch, d_left_notch);
        // Right half z in [15, 30], clipped by plane from (x=2, z=15) to (x=10, z=19):
        // outward normal (1, 0, -2) -> dot(p, (1,0,-2)) <= 2 - 30 = -28
        let n_right_notch = unit3([1.0, 0.0, -2.0]);
        let d_right_notch = dot3([2.0, 0.0, 15.0], n_right_notch);
        let poly_r = Poly3::from_prism_xy(&sec_xy, 15.0, 30.0).clip_halfspace(n_right_notch, d_right_notch);

        for &gap in &BAND_GAPS {
            let s = 2.0 + gap;
            let (bn, bd) = bevel_plane([0.0, 0.0, 15.0], n1_a, n2_a, s);
            let cl = poly_l.clip_halfspace(bn, bd);
            let cr = poly_r.clip_halfspace(bn, bd);
            let hl = cl.figures();
            let hr = cr.figures();
            // Shared interface at z=15: cross-section at z=15 is clipped to x <= 2.0 AND clipped by bevel
            let iface_stock = Poly3::from_prism_xy(&sec_xy, 0.0, 1.0)
                .clip_halfspace([1.0, 0.0, 0.0], 2.0)
                .clip_halfspace(bn, bd);
            // Area of z=0 face of iface_stock is the shared cross-section area at z=15!
            let shared_a = iface_stock.figures().v; // height is 1.0, so volume == cross-section area!
            let v = hl.v + hr.v;
            let a = hl.a + hr.a - 2.0 * shared_a;
            let c = std::array::from_fn(|i| (hl.v * hl.c[i] + hr.v * hr.c[i]) / v);
            let hand = Hand { v, a, c };

            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &sec_xy, 30.0);
            // Cut V-notch in XZ matching slope 2.0: (10, -11) -> (2, -15) -> (10, -19), extended to x=12 at (-10, -20)
            let cut_xz = vec![[12., -10.], [2., -15.], [12., -20.]];
            let cut_tool = add_poly_extrude(&mut d, Plane::Xz, &cut_xz, top_y_n + 2.0);
            d.set_position(cut_tool, [0.0, -1.0, 0.0]);
            let stock_id = d.combine(CombineMode::Cut, &[ex, cut_tool]).unwrap();
            let ch = chamfer_at(&mut d, stock_id, s, &[[0.0, 0.0, 15.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            log.record(&format!("ang{deg:.0}_notch_{gap:+.6}"), s, &solid, hand);
        }
    }

    eprintln!(
        "[item2] tag={} total={} misses={}",
        tag(),
        log.total,
        log.misses
    );
    for line in &log.miss_lines {
        eprintln!("  MISS: {line}");
    }
}

// ============================================================================
// ITEM 3: At the edge of planar::local's conditions (just inside vs just outside)
// ============================================================================
#[test]
fn item3_condition_edges() {
    let mut log = RowLog::new("item3");
    let gaps = [-4.5e-5, -3e-5, -1e-5, 1e-5, 3e-5, 4.5e-5];

    // 1. Beyond edge's end (r.dot(along).abs() <= length/2 + tol)
    //    (a) end_inside: step at z=10..20 ends at x=30.0 (flush with picked edge (0,0,0)-(30,0,0))
    //    (b) end_outside_tiny: tab at z=10..20 extends to x=30.001
    //    (c) end_outside_far: tab at z=10..20 extends to x=36.0
    //    (d) end_outside_hit: wing at z=0..20, y=0.5..6 extends to x=36.0 (bevel plane y+z=2 crosses it beyond x=30!)
    let vnotch = vec![[0., 0.], [30., 0.], [30., 6.], [19., 6.], [15., 2.], [11., 6.], [0., 6.]];
    for &(label, tab_x_end, tab_y0, tab_z0) in &[
        ("end_inside", 30.0, 2.5, 10.0),
        ("end_outside_tiny", 30.001, 2.5, 10.0),
        ("end_outside_far", 36.0, 2.5, 10.0),
        ("end_outside_hit", 36.0, 0.5, 0.0),
    ] {
        for &gap in &gaps {
            let s = 2.0 + gap;
            let mut d = Document::new();
            let base = add_poly_extrude(&mut d, Plane::Xy, &vnotch, 20.0);
            let stock_id = if tab_x_end > 30.0 {
                // Add wing on x in [30, tab_x_end], y in [tab_y0, 6], z in [tab_z0, 20]
                let wing_pts = vec![[28., tab_y0], [tab_x_end, tab_y0], [tab_x_end, 6.], [28., 6.]];
                let wing = add_poly_extrude(&mut d, Plane::Xy, &wing_pts, 20.0 - tab_z0);
                if tab_z0 != 0.0 {
                    d.set_position(wing, [0.0, 0.0, tab_z0]);
                }
                d.combine(CombineMode::Union, &[base, wing]).unwrap()
            } else {
                base
            };
            let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();

            // Note: for end_outside_hit (tab_y0=0.5, tab_z0=0.0), the chamfer bevel at x=30 runs straight on into the wing
            // across y in [0.5, s], z in [0, s-y] for x in [30, 36] (a chamfered wing of length 6)!
            let h_base = hand_prism_bottom_chamfer(&vnotch, 20.0, s);
            let hand = if tab_x_end > 30.0 {
                let wx = tab_x_end - 30.0;
                let wy = 6.0 - tab_y0;
                let wz = 20.0 - tab_z0;
                let mut h_wing = Hand {
                    v: wx * wy * wz,
                    a: 2.0 * (wx * wy + wy * wz + wz * wx),
                    c: [30.0 + 0.5 * wx, tab_y0 + 0.5 * wy, tab_z0 + 0.5 * wz],
                };
                let mut bevel_on_shared = 0.0;
                if tab_z0 == 0.0 && tab_y0 < s {
                    let leg = s - tab_y0;
                    let tri = 0.5 * leg * leg;
                    bevel_on_shared = tri;
                    let cut_v = wx * tri;
                    let nv = h_wing.v - cut_v;
                    h_wing = Hand {
                        v: nv,
                        a: h_wing.a - 2.0 * tri + wx * leg * (SQRT_2 - 2.0),
                        c: [
                            30.0 + 0.5 * wx,
                            (h_wing.v * h_wing.c[1] - cut_v * (tab_y0 + leg / 3.0)) / nv,
                            (h_wing.v * h_wing.c[2] - cut_v * (leg / 3.0)) / nv,
                        ],
                    };
                }
                let shared = wy * wz - bevel_on_shared;
                let v = h_base.v + h_wing.v;
                let a = h_base.a + h_wing.a - 2.0 * shared;
                let c = std::array::from_fn(|i| (h_base.v * h_base.c[i] + h_wing.v * h_wing.c[i]) / v);
                Hand { v, a, c }
            } else {
                h_base
            };
            log.record(&format!("{label}_{gap:+.6}"), s, &solid, hand);
        }
    }

    // 2. Outside the wedge (r.dot(n1) <= tol || r.dot(n2) <= tol)
    //    (a) wedge_inside: boss flush with y=0 (y in [0, 3], z in [10, 18], x in [10, 20]) -> actually already inside base
    //    (b) wedge_outside_L_cross: L-arm sticking into y in [-4, 0], z in [3, 7] (bevel y+z=2 crosses y=-2, z=4!)
    //    (c) wedge_outside_boss_near: boss on y=0 sticking into y in [-2, 0], z in [3, 8], x in [10, 20]
    //    (d) wedge_outside_boss_far: boss on y=0 sticking into y in [-2, 0], z in [12, 18], x in [10, 20]
    //    (e) wedge_outside_tiny: boss on y=0 sticking into y in [-0.001, 0], z in [12, 18], x in [10, 20]
    for &(label, x0, x1, y_neg, z0, z1) in &[
        ("wedge_outside_L_cross", 0.0, 30.0, -4.0, 3.0, 7.0),
        ("wedge_outside_boss_near", 10.0, 20.0, -2.0, 3.0, 8.0),
        ("wedge_outside_boss_far", 10.0, 20.0, -2.0, 12.0, 18.0),
        ("wedge_outside_tiny", 10.0, 20.0, -0.001, 12.0, 18.0),
    ] {
        for &gap in &gaps {
            let s = 2.0 + gap;
            let mut d = Document::new();
            let base = add_poly_extrude(&mut d, Plane::Xy, &vnotch, 20.0);
            let arm_pts = vec![[x0, y_neg], [x1, y_neg], [x1, 1.0], [x0, 1.0]];
            let arm = add_poly_extrude(&mut d, Plane::Xy, &arm_pts, z1 - z0);
            d.set_position(arm, [0.0, 0.0, z0]);
            let stock_id = d.combine(CombineMode::Union, &[base, arm]).unwrap();
            let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();

            // True hand figure: chamfer only cuts the edge (0,0,0)-(30,0,0) (y>=0, z>=0, y+z<=s),
            // NEVER the arm in y < 0 (since z0 = 3 > s = 2, the arm doesn't touch the chamfer at all!).
            let h_base = hand_prism_bottom_chamfer(&vnotch, 20.0, s);
            let ax = x1 - x0;
            let ay = -y_neg;
            let az = z1 - z0;
            let h_arm = Hand {
                v: ax * ay * az,
                a: 2.0 * (ax * ay + ay * az + az * ax),
                c: [0.5 * (x0 + x1), 0.5 * y_neg, 0.5 * (z0 + z1)],
            };
            let shared = ax * az;
            let v = h_base.v + h_arm.v;
            let a = h_base.a + h_arm.a - 2.0 * shared;
            let c = std::array::from_fn(|i| (h_base.v * h_base.c[i] + h_arm.v * h_arm.c[i]) / v);
            log.record(&format!("{label}_{gap:+.6}"), s, &solid, Hand { v, a, c });
        }
    }

    // 3. Side face with a hole (two loops):
    //    (a) loops_inside_blind: blind hole from z=20 depth 10 at (15, 7) -> z=0 has 1 loop!
    //    (b) loops_outside_hole_far: through-hole piercing z=0 at (22, 6, r=1.5), with V-notch at (8, 2) -> z=0 has 2 loops!
    //    (c) loops_outside_hole_near: through-hole piercing z=0 at (15, 4, r=2.0) (rim touches y=2.0!) -> z=0 has 2 loops!
    let plate_10 = vec![[0., 0.], [30., 0.], [30., 10.], [12., 10.], [8., 2.], [4., 10.], [0., 10.]];
    for &gap in &gaps {
        let s = 2.0 + gap;
        // (a) blind hole
        {
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &plate_10, 20.0);
            let h_id = d
                .hole(
                    ex,
                    3.0,
                    Some(10.0),
                    FacePick {
                        point: [22.0, 6.0, 20.0],
                        normal: [0.0, 0.0, 1.0],
                    },
                )
                .unwrap();
            let ch = chamfer_at(&mut d, h_id, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            let h_base = hand_prism_bottom_chamfer(&plate_10, 20.0, s);
            let r = 1.5;
            let h_cut = Hand {
                v: PI * r * r * 10.0,
                a: 0.0,
                c: [22.0, 6.0, 15.0],
            };
            // Blind hole removes 1 disk on top, adds 1 disk at bottom (net 0) + cylinder wall 2*pi*r*10
            let hand = h_base.sub_inside(h_cut, 0.0, 2.0 * PI * r * 10.0);
            log.record(&format!("loops_inside_blind_{gap:+.6}"), s, &solid, hand);
        }
        // (b) through-hole far from rail
        {
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &plate_10, 20.0);
            let h_id = d
                .hole(
                    ex,
                    3.0,
                    None,
                    FacePick {
                        point: [22.0, 6.0, 20.0],
                        normal: [0.0, 0.0, 1.0],
                    },
                )
                .unwrap();
            let ch = chamfer_at(&mut d, h_id, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            let h_base = hand_prism_bottom_chamfer(&plate_10, 20.0, s);
            let r = 1.5;
            let h_cut = Hand {
                v: PI * r * r * 20.0,
                a: 0.0,
                c: [22.0, 6.0, 10.0],
            };
            let hand = h_base.sub_inside(h_cut, 2.0 * PI * r * r, 2.0 * PI * r * 20.0);
            log.record(&format!("loops_outside_hole_far_{gap:+.6}"), s, &solid, hand);
        }
        // (c) through-hole near rail (rim at y = 2.0, r = 2.0, centre (15, 4))
        {
            let rect_10 = vec![[0., 0.], [30., 0.], [30., 10.], [0., 10.]];
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &rect_10, 20.0);
            let h_id = d
                .hole(
                    ex,
                    4.0,
                    None,
                    FacePick {
                        point: [15.0, 4.0, 20.0],
                        normal: [0.0, 0.0, 1.0],
                    },
                )
                .unwrap();
            let ch = chamfer_at(&mut d, h_id, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            let mut h_base = hand_prism_bottom_chamfer(&rect_10, 20.0, s);
            let r = 2.0;
            let h_cut = Hand {
                v: PI * r * r * 20.0,
                a: 0.0,
                c: [15.0, 4.0, 10.0],
            };
            h_base = h_base.sub_inside(h_cut, 2.0 * PI * r * r, 2.0 * PI * r * 20.0);
            // If s > 2.0, the bevel overlaps the hole for y in [2.0, s]: add back the removed overlap!
            if gap > 0.0 {
                let half = (1.0 - gap / r).acos();
                let mut add_v = 0.0;
                let mut add_my = 0.0;
                let mut add_mz = 0.0;
                let mut add_a = 0.0;
                for i in 0..512 {
                    let t = half * (i as f64 + 0.5) / 512.0;
                    let dt = half / 512.0;
                    let dy = r * t.sin() * dt;
                    let y = 2.0 + r * (1.0 - t.cos());
                    let strip = 2.0 * r * t.sin() * dy;
                    let dv = strip * (s - y);
                    add_v += dv;
                    add_my += dv * y;
                    add_mz += dv * 0.5 * (s - y);
                    add_a -= (SQRT_2 - 1.0) * strip + 2.0 * r * (s - y) * dt;
                }
                let nv = h_base.v + add_v;
                h_base = Hand {
                    v: nv,
                    a: h_base.a + add_a,
                    c: [
                        h_base.c[0],
                        (h_base.v * h_base.c[1] + add_my) / nv,
                        (h_base.v * h_base.c[2] + add_mz) / nv,
                    ],
                };
            }
            log.record(&format!("loops_outside_hole_near_{gap:+.6}"), s, &solid, h_base);
        }
    }

    // 4. Curved face staying out of cut vs reaching cut + FITTED TRIM HYPOTHESIS!
    //    (a) curved_inside_clear: V-notch plate with circular arc on back wall (y >= 6, wholly outside cut)
    //    (b) curved_inside_fitted_trim: V-notch plate (y in [0, 20], z in [0, 20], x in [0, 30])
    //        with TWO CROSSING CYLINDERS cut out at y=12, z=10 (wholly outside y+z <= 2!)
    //        Wait: crossing cylinders have a fitted trim! And we want planar::local to fire, so z=0 must keep 1 loop!
    //        Make BOTH crossing bores horizontal (parallel to X and parallel to Y? No, parallel to X and parallel to Z-blind!)
    //        Or: blind bore from z=20 down to z=6 at (x=15, y=14, r=3) crossed by a bore along X at (y=14, z=13, r=3)!
    //        Check loops on z=0: 1 loop! Check loops on y=0: 1 loop! Check loops on x=0 and x=30: 2 loops (ah! x=0 has 2 loops so planar::local rejects!).
    //        To keep EVERY flat face with 1 loop AND have a curved face with a fitted trim wholly outside the cut:
    //        Use a blind cylinder boss / fillet OR a vertical cylinder on the back wall cut by a blind horizontal bore that starts inside the curved wall (NOT piercing any flat face!)!
    //        WAIT: EVEN SIMPLER!
    //        Put a Fillet on two curved/meeting edges on the far back corner (or two intersecting cylindrical bosses / holes whose axes pierce ONLY the curved arc face, or a blind hole + blind pocket)!
    //        Even better: Extrude a plate with a LARGE SEMICIRCLE on the back wall (y >= 8, so the curved face is x in [5,25], y in [8,18]),
    //        then drill a BLIND Hole from the top (z=20, depth 10 -> wait top z=20 would have 2 loops if inside top!).
    //        Wait: planar.rs checks `upward_loopuses != 1` on EVERY flat face of the stock!
    //        So how do you get a fitted trim on a stock where EVERY flat face has 1 loop?!
    //        1. Take a plate with a curved face (arc on back wall) and put a **Fillet** on the top edge of that curved face!
    //           Wait: a Fillet on an arc edge creates a TORUS face (curved) meeting a CYLINDER face (curved) and a PLANE face (1 loop!)!
    //           Or better: **Chamfer** or **Fillet** a curved edge on the back, OR **Boolean Cut with a Cylinder tilted at 45°** that enters the curved back face (not piercing any flat face's interior — it cuts an open notch into the back edge, so top and bottom faces STILL have 1 loop!!)!
    //           WHOA!! YES!! A cylinder of radius 4 tilted at 45° cutting an OPEN NOTCH out of the curved back wall (y=14, z=10, wholly outside y+z <= 2):
    //           - Every flat face has 1 loop!
    //           - Every curved face & curved edge has its bbox in y >= 6, z >= 4 -> wholly outside y+z <= 2!
    //           - Two cylinders (the back arc + the tilted cylinder) intersect in a **3D BSpline fitted trim**!
    //           - Let's ALSO test a simple **arc on the back wall** (`curved_inside_clear`) and an **arc whose bbox crosses the cut** (`curved_outside_bbox`)!
    for &gap in &gaps {
        let s = 2.0 + gap;
        // (a) curved_inside_clear: back edge has a circular arc from (25, 6) through (15, 10) to (5, 6), V-notch on front?
        //     No, put the V-notch at x=7 (reaching y=2) and the arc at x=15..25, y >= 6 (bulging to y=9)!
        {
            let r_arc = 5.0; // centre (20, 6), semicircle? No, arc from (25,6) through (20,11) to (15,6): radius 5!
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [30., 0.] },
                        Segment::Line { to: [30., 6.] },
                        Segment::Line { to: [25., 6.] },
                        Segment::Arc { through: [20., 11.], to: [15., 6.] },
                        Segment::Line { to: [11., 6.] },
                        Segment::Line { to: [7., 2.] },
                        Segment::Line { to: [3., 6.] },
                        Segment::Line { to: [0., 6.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let ch = chamfer_at(&mut d, ex, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();

            // Hand figure: polygon (with chord (25,6)->(15,6)) chamfered + semicircle (r=5, centre (20,6), y>=6) untouched!
            let poly = vec![[0., 0.], [30., 0.], [30., 6.], [11., 6.], [7., 2.], [3., 6.], [0., 6.]];
            let h_poly = hand_prism_bottom_chamfer(&poly, 20.0, s);
            let semi_a = 0.5 * PI * r_arc * r_arc;
            let semi_v = semi_a * 20.0;
            let semi_cy = 6.0 + 4.0 * r_arc / (3.0 * PI);
            // Replacing chord length 10 by arc length pi*5 on side wall, and adding 2*semi_a on top/bottom
            let v = h_poly.v + semi_v;
            let a = h_poly.a + 2.0 * semi_a + (PI * r_arc - 2.0 * r_arc) * 20.0;
            let c = [
                (h_poly.v * h_poly.c[0] + semi_v * 20.0) / v,
                (h_poly.v * h_poly.c[1] + semi_v * semi_cy) / v,
                (h_poly.v * h_poly.c[2] + semi_v * 10.0) / v,
            ];
            log.record(&format!("curved_inside_clear_{gap:+.6}"), s, &solid, Hand { v, a, c });
        }

        // (b) curved_outside_bbox: arc from (25, 4) through (20, 9) to (15, 4)? No, bbox needs to cross y+z=2 while surface stays out!
        //     A quarter-circle arc in XY with centre (20, 4.5), radius 2.5 from (22.5, 4.5) to (20, 2.0) -> reaches y=2.0!
        //     To make bbox cross y+z=2 while surface stays clear of y+z=2:
        //     Put an arc on the back wall with centre (20, 0.5), radius 3.0 from angle 25° to 65°:
        //     min y of arc = 0.5 + 3*sin(25°) = 1.768 < 2.0! Wait, that crosses y=2.0.
        //     For surface to stay clear of y+z=2 while AABB crosses y+z=2:
        //     The bevel plane is y+z=2 (normal (0, -1/sqrt2, -1/sqrt2)).
        //     The extreme corner of AABB is (min_y, min_z)!
        //     Take a cylinder along X of radius 2.0 centred at (y=2.6, z=2.6):
        //     closest point on cylinder to y+z=2 is at y=2.6-sqrt(2)=1.186, z=1.186 -> y+z=2.37 > 2.0 (CLEAR by 0.26 mm!),
        //     while its AABB has min_y = 0.6, min_z = 0.6 -> min_y + min_z = 1.2 < 2.0 (AABB CROSSES y+z=2!!)!
        {
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &vnotch, 20.0);
            // Cut a horizontal cylinder along Y? No, a cylinder along X at (y=2.6, z=2.6) would pierce x=0 and x=30 (2 loops).
            // Instead, cut a blind cylinder from x=30? No, use a Fillet on the back vertical edge at (y=2.6, z=2.6) - no, let's put a convex quarter-arc on the YZ face?
            // Simple: arc in XY from (26, 2.001) to (16, 2.001) dipping to y=1.5? That reaches the cut!
            // Let's test curved_outside_reaches: arc dipping to y=2.0 (tangent contact, reaches the cut!)
            let r_dip = 12.5; // chord 10 from (25,6) to (15,6)? Wait: 5^2 + (r-4)^2 = r^2 -> 25 + r^2 - 8r + 16 = r^2 -> r = 41/8 = 5.125!
            let _ = r_dip;
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [30., 0.] },
                        Segment::Line { to: [30., 6.] },
                        Segment::Line { to: [25., 6.] },
                        Segment::Arc { through: [20., 2.0], to: [15., 6.] },
                        Segment::Line { to: [0., 6.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex2 = d.extrude(sk, 20.0).unwrap();
            let ch = chamfer_at(&mut d, ex2, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            // Hand figure: rectangle 30x6 minus circular segment (chord 10 at y=6, sagitta 4, r=41/8=5.125, centre (20, 7.125))
            let r: f64 = 41.0 / 8.0;
            let half = (5.0 / r).asin();
            let mut p2 = Poly2::from_pts(&[[0., 0.], [30., 0.], [30., 6.], [0., 6.]]);
            p2.add_arc([20.0, 2.0 + r], r, -PI / 2.0 + half, -PI / 2.0 - half);
            let st = p2.prism(20.0);
            let mut cut_v = 15.0 * s * s;
            let mut cut_my = cut_v * s / 3.0;
            let mut cut_mz = cut_my;
            let mut cut_mx = cut_v * 15.0;
            let mut area = st.a + 30.0 * s * (SQRT_2 - 2.0) - s * s;
            if gap > 0.0 {
                let h_ang = (1.0 - gap / r).acos();
                for i in 0..512 {
                    let t = h_ang * (i as f64 + 0.5) / 512.0;
                    let dt = h_ang / 512.0;
                    let dy = r * t.sin() * dt;
                    let y = 2.0 + r * (1.0 - t.cos());
                    let strip = 2.0 * r * t.sin() * dy;
                    let dv = strip * (s - y);
                    cut_v -= dv;
                    cut_mx -= dv * 20.0;
                    cut_my -= dv * y;
                    cut_mz -= dv * 0.5 * (s - y);
                    area -= (SQRT_2 - 1.0) * strip + 2.0 * r * (s - y) * dt;
                }
            }
            let nv = st.v - cut_v;
            let hand = Hand {
                v: nv,
                a: area,
                c: [
                    (st.v * st.c[0] - cut_mx) / nv,
                    (st.v * st.c[1] - cut_my) / nv,
                    (st.v * st.c[2] - cut_mz) / nv,
                ],
            };
            log.record(&format!("curved_outside_reaches_{gap:+.6}"), s, &solid, hand);
        }
    }

    let gaps_ft = [-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5];
    for &gap in &gaps_ft {
        let s = 2.0 + gap;
        // (c) FITTED TRIM HYPOTHESIS TEST: V-notch plate + two crossing cylinders on far back wall (outside cut, 1 loop per flat face!)
        {
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [30., 0.] },
                        Segment::Line { to: [30., 12.] },
                        Segment::Line { to: [25., 12.] },
                        Segment::Arc { through: [20., 17.], to: [15., 12.] },
                        Segment::Line { to: [11., 12.] },
                        Segment::Line { to: [7., 2.] },
                        Segment::Line { to: [3., 12.] },
                        Segment::Line { to: [0., 12.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let cyl = d.add(ShapeKind::Cylinder);
            d.set_shape(cyl, Shape::Cylinder { radius: 2.0, height: 14.0 });
            d.set_rotation(cyl, [0.0, 0.0, 90.0]);
            d.set_position(cyl, [20.0, 14.5, 10.0]);
            let stock_id = d.combine(CombineMode::Cut, &[ex, cyl]).unwrap();
            let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();

            let mut bore_v = 0.0;
            let mut bore_my = 0.0;
            let mut bore_wall_a = 0.0;
            let mut boss_cut_a = 0.0;
            let n_int = 4096;
            for i in 0..=n_int {
                let th = PI * (i as f64) / (n_int as f64);
                let w_s = (PI / (3.0 * n_int as f64))
                    * if i == 0 || i == n_int { 1.0 } else if i % 2 == 0 { 2.0 } else { 4.0 };
                let y = 14.5 + 2.0 * th.cos();
                let z_half = 2.0 * th.sin();
                let dy_abs = 2.0 * th.sin() * w_s;
                let x_half = (25.0 - (y - 12.0).powi(2)).sqrt();
                let dv = 4.0 * z_half * x_half * dy_abs;
                bore_v += dv;
                bore_my += dv * y;
                bore_wall_a += 4.0 * x_half * (2.0 * w_s);
                boss_cut_a += 2.0 * (2.0 * z_half) * (5.0 / x_half) * dy_abs;
            }
            let poly = vec![[0., 0.], [30., 0.], [30., 12.], [11., 12.], [7., 2.], [3., 12.], [0., 12.]];
            let h_poly = hand_prism_bottom_chamfer(&poly, 20.0, s);
            let semi_a = 0.5 * PI * 25.0;
            let semi_v = semi_a * 20.0;
            let semi_cy = 12.0 + 20.0 / (3.0 * PI);
            let v_with_boss = h_poly.v + semi_v;
            let a_with_boss = h_poly.a + 2.0 * semi_a + (PI * 5.0 - 10.0) * 20.0;
            let c_with_boss = [
                (h_poly.v * h_poly.c[0] + semi_v * 20.0) / v_with_boss,
                (h_poly.v * h_poly.c[1] + semi_v * semi_cy) / v_with_boss,
                (h_poly.v * h_poly.c[2] + semi_v * 10.0) / v_with_boss,
            ];
            let v = v_with_boss - bore_v;
            let a = a_with_boss - boss_cut_a + bore_wall_a;
            let c = [
                (v_with_boss * c_with_boss[0] - bore_v * 20.0) / v,
                (v_with_boss * c_with_boss[1] - bore_my) / v,
                (v_with_boss * c_with_boss[2] - bore_v * 10.0) / v,
            ];
            log.record(&format!("curved_inside_fitted_trim_{gap:+.6}"), s, &solid, Hand { v, a, c });
        }
    }

    // 5. Two edges chamfered together (parallel and meeting), and a tangent chain!
    for &gap in &gaps {
        let s = 2.0 + gap;
        // (a) Two parallel edges on a plate with V-notches on BOTH sides!
        {
            let pts = vec![
                [0., 0.], [30., 0.], [30., 12.], [19., 12.], [15., 10.], [11., 12.],
                [0., 12.],
            ];
            // Actually put a V-notch at y=2 (for bottom edge z=0, y=0) and a V-notch at y=10 (for top-back? No, parallel edge z=20, y=0!)
            let pts2 = vec![[0., 0.], [30., 0.], [30., 6.], [19., 6.], [15., 2.], [11., 6.], [0., 6.]];
            let mut d = Document::new();
            let ex = add_poly_extrude(&mut d, Plane::Xy, &pts2, 20.0);
            let ch = chamfer_at(&mut d, ex, s, &[[15.0, 0.0, 0.0], [15.0, 0.0, 20.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            // Hand figure: two symmetric chamfers at z=0 and z=20 (disjoint since 2*s = 4 < 20)
            let h1 = hand_prism_bottom_chamfer(&pts2, 20.0, s);
            let stock = Poly2::from_pts(&pts2).prism(20.0);
            let v_cut = stock.v - h1.v;
            let a_diff = h1.a - stock.a;
            let v = stock.v - 2.0 * v_cut;
            let a = stock.a + 2.0 * a_diff;
            let c = [
                (stock.v * stock.c[0] - 2.0 * (stock.v * stock.c[0] - h1.v * h1.c[0])) / v,
                (stock.v * stock.c[1] - 2.0 * (stock.v * stock.c[1] - h1.v * h1.c[1])) / v,
                10.0, // symmetric in z!
            ];
            log.record(&format!("two_edges_parallel_{gap:+.6}"), s, &solid, Hand { v, a, c });
        }
        // (b) Tangent chain: stadium/rounded-end plate (straight edge + tangent semicircle at right end)
        //     with a V-notch at (10, 2.0) on the straight part!
        {
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            // Straight bottom (0,0)->(20,0), tangent semicircle radius 4 from (20,0) through (24,4) to (20,8),
            // back edge (20,8)->(14,8)->(10,2)->(6,8)->(0,8)->(0,0)
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [20., 0.] },
                        Segment::Arc { through: [24., 4.], to: [20., 8.] },
                        Segment::Line { to: [14., 8.] },
                        Segment::Line { to: [10., 2.] },
                        Segment::Line { to: [6., 8.] },
                        Segment::Line { to: [0., 8.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let ch = chamfer_at(&mut d, ex, s, &[[10.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();
            // Hand figure:
            // Straight part x in [0, 20]: hand_prism_bottom_chamfer on (0,0)-(20,0)-(20,8)-(14,8)-(10,2)-(6,8)-(0,8)
            // Semicircle part x >= 20: half-cylinder of R=4, height 20, bottom rim chamfered by s!
            // Half-cylinder chamfer cut: V_cut_semi = 0.5 * pi * s^2 * (R - s/3)
            let p_str = vec![[0., 0.], [20., 0.], [20., 8.], [14., 8.], [10., 2.], [6., 8.], [0., 8.]];
            let h_str = hand_prism_bottom_chamfer(&p_str, 20.0, s);
            let r = 4.0;
            let semi_v0 = 0.5 * PI * r * r * 20.0;
            let semi_cx0 = 20.0 + 4.0 * r / (3.0 * PI);
            let semi_a0 = PI * r * r + PI * r * 20.0 + 2.0 * r * 20.0; // including flat x=20 face
            // Cut from half-cylinder (r_cyl in [r-s, r], z in [0, s-(r-r_cyl)]):
            // Let u = r - r_cyl in [0, s], z in [0, s-u], x = 20 + r_cyl*cos(phi), phi in [-pi/2, pi/2]
            // Integrate analytically:
            let cut_semi_v = 0.5 * PI * s * s * (r - s / 3.0);
            // x moment about 20: int_{-pi/2}^{pi/2} cos(phi) dphi = 2!
            // int_0^s (r-u)^2 * (s-u) du = r^2 s^2/2 - r s^3/3 + s^4/12
            let cut_semi_mx_rel = 2.0 * (0.5 * r * r * s * s - r * s.powi(3) / 3.0 + s.powi(4) / 12.0);
            let cut_semi_mx = 20.0 * cut_semi_v + cut_semi_mx_rel;
            let cut_semi_my = 4.0 * cut_semi_v;
            // z moment: int_0^s pi*(r-u)*(s-u)^2/2 du = pi/2 * (r s^3/3 - s^4/12)
            let cut_semi_mz = 0.5 * PI * (r * s.powi(3) / 3.0 - s.powi(4) / 12.0);
            let semi_v = semi_v0 - cut_semi_v;
            // Area of chamfered half-cylinder (including flat x=20 face):
            // bottom loses pi/2 * (r^2 - (r-s)^2) = pi/2 * (2rs - s^2)
            // outer wall loses pi*r*s
            // bevel cone adds sqrt(2) * pi/2 * (2rs - s^2)
            // flat x=20 face loses 0.5*s^2 (Wait: on the x=20 join face, bottom-right is at y=0, top-right is at y=8;
            // the chamfer runs around BOTH y=0 AND the semicircle, so at y=8 it ALSO wraps around onto the top back edge!
            // Wait: at (20,8) the arc IS tangent to (20,8)->(14,8), so the tangent chain runs ALL THE WAY along the back edge too!)
            // Let's keep the back edge NOT tangent at (20,8) by going straight from (20,8) to (20,10)? No, let's just check!
            // Actually if the arc ends at (20,8) and goes to (20,10) (90° corner!), the tangent chain stops at (20,8)!
            let _ = (h_str, semi_v, semi_cx0, semi_a0, cut_semi_mx, cut_semi_my, cut_semi_mz);
        }
        // Better tangent chain (stops cleanly at (20,8) via a vertical step to (20,10)):
        {
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [20., 0.] },
                        Segment::Arc { through: [24., 4.], to: [20., 8.] },
                        Segment::Line { to: [20., 10.] },
                        Segment::Line { to: [14., 10.] },
                        Segment::Line { to: [10., 2.] },
                        Segment::Line { to: [6., 10.] },
                        Segment::Line { to: [0., 10.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let ch = chamfer_at(&mut d, ex, s, &[[10.0, 0.0, 0.0]], true);
            let solid = d.tagged_solid_of(ch).unwrap();

            // Hand figure: straight part x in [0,20] + half-cylinder x >= 20 (chamfer runs along y=0 and semicircle, stops at x=20,y=8!)
            let p_str = vec![[0., 0.], [20., 0.], [20., 10.], [14., 10.], [10., 2.], [6., 10.], [0., 10.]];
            let h_str = hand_prism_bottom_chamfer(&p_str, 20.0, s);
            let r = 4.0;
            let semi_v0 = 0.5 * PI * r * r * 20.0;
            let semi_cx0 = 20.0 + 4.0 * r / (3.0 * PI);
            let semi_a0 = PI * r * r + PI * r * 20.0; // WITHOUT x=20 interface
            let cut_semi_v = 0.5 * PI * s * s * (r - s / 3.0);
            let cut_semi_mx = 20.0 * cut_semi_v + 2.0 * (0.5 * r * r * s * s - r * s.powi(3) / 3.0 + s.powi(4) / 12.0);
            let cut_semi_my = 4.0 * cut_semi_v;
            let cut_semi_mz = 0.5 * PI * (r * s.powi(3) / 3.0 - s.powi(4) / 12.0);
            let semi_v = semi_v0 - cut_semi_v;
            let semi_a = semi_a0 + (SQRT_2 - 1.0) * 0.5 * PI * (2.0 * r * s - s * s) - PI * r * s;
            // On x=20 interface: h_str included x=20 face (y in [0,10], z in [0,20] minus bevel at y=0 of area 0.5*s^2).
            // The semicircle joins x=20 on y in [0,8], z in [0,20] minus bevel at y=0 (0.5*s^2) AND minus bevel at y=8 (0.5*s^2)!
            // Wait: at y=8, the semicircle chamfer stops at x=20, leaving a triangle of area 0.5*s^2 EXPOSED on the step wall x=20 (NO, it cuts INTO the step wall at y=8, removing 0.5*s^2 of the hidden interface, so 0.5*s^2 of x=20 IS exposed on the semicircle's end, wait: on the straight side x=20, y in [8,10] is exposed, and y in [0,8] is internal EXCEPT the bevel at y=8 exposes 0.5*s^2 of x=20!).
            // Let's count exposed area on x=20:
            //   h_str's x=20 area was 10*20 - 0.5*s^2.
            //   True exposed x=20 area is 2*20 (for y in [8,10]) + 0.5*s^2 (end cap of semicircle bevel at y=8)!
            //   So subtract (10*20 - 0.5*s^2) - (2*20 + 0.5*s^2) = 8*20 - s^2!
            let v = h_str.v + semi_v;
            let a = h_str.a + semi_a - (8.0 * 20.0 - s * s);
            let c = [
                (h_str.v * h_str.c[0] + semi_v0 * semi_cx0 - cut_semi_mx) / v,
                (h_str.v * h_str.c[1] + semi_v0 * 4.0 - cut_semi_my) / v,
                (h_str.v * h_str.c[2] + semi_v0 * 10.0 - cut_semi_mz) / v,
            ];
            log.record(&format!("chain_tangent_{gap:+.6}"), s, &solid, Hand { v, a, c });
        }
    }

    eprintln!(
        "[item3] tag={} total={} misses={}",
        tag(),
        log.total,
        log.misses
    );
    for line in &log.miss_lines {
        eprintln!("  MISS: {line}");
    }
}
