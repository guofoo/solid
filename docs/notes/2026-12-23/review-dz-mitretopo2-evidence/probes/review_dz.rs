//! Review DZ's probe (not product code; removed from the worktree before the review ends).
//! Builds the Shell documents listed in $REVIEW_DZ_LIST, one a line:
//!   part wall axis deg scale x entries
//! (deg < 0 mirrors in the plane normal to `axis`; deg > 0 turns about `axis`; x moves along X,
//! entries is a comma list of new,cmd,mesh), and writes one TSV row per entry with the outcome,
//! the raw and written figures, their steps, the centre and the hand figures computed here from
//! the part's dimensions (this file reads no file of the branch's tests).
use solid_engine::{placement_matrix, shown_step, FacePick, MeshEngine, Outline, Plane, Plane3, Segment, Solid};
use solid_model::{CombineMode, Document, ItemId, Kind};
use std::f64::consts::SQRT_2;
use std::io::Write;
use std::time::Duration;

const LOSS: f64 = 2. - SQRT_2;

struct Ctx {
    d: Document,
    k: f64,
    o: [f64; 3],
}

impl Ctx {
    fn s(&self, p: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| self.o[i] + p[i] * self.k)
    }
    fn rect_sk(&mut self, z: f64, c: [f64; 2], size: [f64; 2]) -> ItemId {
        let k = self.k;
        let sk = self.d.add_sketch_placed(Plane::Xy, self.s([0., 0., z]), [0.; 3]).unwrap();
        self.d
            .sketch_centre_rectangle(sk, [k * c[0], k * c[1]], [k * size[0], k * size[1]], None, false, &[])
            .unwrap();
        sk
    }
    fn rect(&mut self, z: f64, c: [f64; 2], size: [f64; 2], h: f64) -> ItemId {
        let sk = self.rect_sk(z, c, size);
        self.d.extrude(sk, self.k * h).unwrap()
    }
    /// A path on `plane` placed at `pos` (unscaled sketch coordinates).
    fn poly(&mut self, plane: Plane, pos: [f64; 3], pts: &[[f64; 2]], h: f64) -> ItemId {
        let k = self.k;
        let sk = self.d.add_sketch_placed(plane, self.s(pos), [0.; 3]).unwrap();
        let uv: Vec<[f64; 2]> = pts.iter().map(|q| [k * q[0], k * q[1]]).collect();
        self.d
            .sketch_add(sk, Outline::Path { start: uv[0], segments: uv[1..].iter().map(|&to| Segment::Line { to }).collect() })
            .unwrap();
        self.d.extrude(sk, k * h).unwrap()
    }
    fn union(&mut self, a: ItemId, b: ItemId) -> ItemId {
        self.d.combine(CombineMode::Union, &[a, b]).unwrap()
    }
    fn cut(&mut self, a: ItemId, b: ItemId) -> ItemId {
        self.d.combine(CombineMode::Cut, &[a, b]).unwrap()
    }
    fn step(&mut self, base: ItemId, z: f64, c: [f64; 2], size: [f64; 2], h: f64, pocket: bool) -> ItemId {
        let tool = self.rect(z, c, size, if pocket { -h } else { h });
        if pocket {
            self.cut(base, tool)
        } else {
            self.union(base, tool)
        }
    }
    /// A Rib from an open path on the XZ plane (x, z points), of `thick` across Y.
    fn rib(&mut self, base: ItemId, pts: &[[f64; 2]], thick: f64) -> ItemId {
        let k = self.k;
        let sk = self.d.add_sketch_placed(Plane::Xz, self.o, [0.; 3]).unwrap();
        let q: Vec<[f64; 2]> = pts.iter().map(|p| [k * p[0], -k * p[1]]).collect();
        self.d.sketch_add_path(sk, q[0], &q[1..].iter().map(|&to| Segment::Line { to }).collect::<Vec<_>>(), &[]).unwrap();
        let rev = self.d.revision();
        self.d.commit_built_section(rev, &Kind::Rib { source: base, sketch: sk, thickness: k * thick, flipped: false }).unwrap()
    }
    fn chamfer(&mut self, b: ItemId, size: f64, edges: &[[f64; 3]]) -> ItemId {
        let e = edges.iter().map(|&p| self.s(p)).collect();
        self.d.chamfer(b, self.k * size, e).unwrap()
    }
    fn pick(&self, p: [f64; 3], n: [f64; 3]) -> FacePick {
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        FacePick { point: self.s(p), normal: n.map(|c| c / l) }
    }
}

// ---------------------------------------------------------------- hand figures (unit scale)

/// Volume and lateral (vertical) area of a union of axis boxes, by compressed cells.
fn boxes(bx: &[[f64; 6]]) -> (f64, f64) {
    let mut xs = vec![];
    let mut ys = vec![];
    let mut zs = vec![];
    for b in bx {
        xs.extend([b[0], b[3]]);
        ys.extend([b[1], b[4]]);
        zs.extend([b[2], b[5]]);
    }
    for v in [&mut xs, &mut ys, &mut zs] {
        v.sort_by(f64::total_cmp);
        v.dedup();
    }
    let (nx, ny, nz) = (xs.len().max(1) - 1, ys.len().max(1) - 1, zs.len().max(1) - 1);
    let inside = |i: usize, j: usize, l: usize| -> bool {
        if i >= nx || j >= ny || l >= nz {
            return false;
        }
        let c = [(xs[i] + xs[i + 1]) / 2., (ys[j] + ys[j + 1]) / 2., (zs[l] + zs[l + 1]) / 2.];
        bx.iter().any(|b| (0..3).all(|a| c[a] > b[a] && c[a] < b[a + 3]))
    };
    let (mut v, mut lat) = (0., 0.);
    for i in 0..nx {
        for j in 0..ny {
            for l in 0..nz {
                let (dx, dy, dz) = (xs[i + 1] - xs[i], ys[j + 1] - ys[j], zs[l + 1] - zs[l]);
                let me = inside(i, j, l);
                if me {
                    v += dx * dy * dz;
                }
                // faces toward +x and +y, and the lowest ones toward -x and -y
                if me != inside(i + 1, j, l) {
                    lat += dy * dz;
                }
                if me != inside(i, j + 1, l) {
                    lat += dx * dz;
                }
                if i == 0 && me {
                    lat += dy * dz;
                }
                if j == 0 && me {
                    lat += dx * dz;
                }
            }
        }
    }
    (v, lat)
}

/// Area and perimeter of a union of rectangles [x0, y0, x1, y1].
fn rects(r: &[[f64; 4]]) -> (f64, f64) {
    let b: Vec<[f64; 6]> = r.iter().filter(|q| q[2] > q[0] && q[3] > q[1]).map(|q| [q[0], q[1], 0., q[2], q[3], 1.]).collect();
    if b.is_empty() {
        return (0., 0.);
    }
    boxes(&b)
}

#[derive(Clone)]
struct Bx {
    c: [f64; 2],
    s: [f64; 2],
    h: f64,
}

/// A frustum (bottom open), slopes per side -x,+x,-y,+y (inward run per rise), with
/// bosses (already merged where they touch; eroded), pockets (dilated, united), islands
/// (bosses on a pocket floor at `floor` below the top), and flush bosses at the +x top edge.
#[derive(Clone)]
struct Frustum {
    w: f64,
    d: f64,
    h: f64,
    k: [f64; 4],
    bosses: Vec<Bx>,
    pockets: Vec<Bx>,
    islands: Vec<(Bx, f64)>,
    flush: Vec<Bx>,
}

impl Frustum {
    fn skin(&self, u: f64) -> (f64, f64, f64) {
        let s = self.k.map(|k| k.hypot(1.));
        let x0 = self.w - u * (s[0] + s[1]);
        let y0 = self.d - u * (s[2] + s[3]);
        let h = self.h - u;
        let kx = self.k[0] + self.k[1];
        let ky = self.k[2] + self.k[3];
        let (xt, yt) = (x0 - kx * h, y0 - ky * h);
        let mut v = h * x0 * y0 - (x0 * ky + y0 * kx) * h * h / 2. + kx * ky * h * h * h / 3.;
        let mut a = x0 * y0 + xt * yt + (y0 + yt) / 2. * h * (s[0] + s[1]) + (x0 + xt) / 2. * h * (s[2] + s[3]);
        let mouth = x0 * y0;
        let top = self.h - u;
        for b in &self.bosses {
            let (w, l) = (b.s[0] - 2. * u, b.s[1] - 2. * u);
            if w > 0. && l > 0. {
                v += w * l * b.h;
                a += 2. * (w + l) * b.h;
            }
        }
        for b in &self.flush {
            let (w, l) = (b.s[0] - 2. * u, b.s[1] - 2. * u);
            if w > 0. && l > 0. {
                v += w * l * b.h;
                a += 2. * (w + l) * b.h;
                let k = self.k[1];
                let base = u * (1. + k - s[1]);
                let rise = base / k;
                v += base * rise / 2. * l;
                a += base * rise + l * (rise * (s[1] - 1.) - base);
            }
        }
        let grown: Vec<[f64; 6]> = self
            .pockets
            .iter()
            .map(|p| {
                let hx = p.s[0] / 2. + u;
                let hy = p.s[1] / 2. + u;
                [p.c[0] - hx, p.c[1] - hy, top - p.h, p.c[0] + hx, p.c[1] + hy, top]
            })
            .collect();
        if !grown.is_empty() {
            let (pv, pl) = boxes(&grown);
            v -= pv;
            a += pl;
        }
        for (b, _floor) in &self.islands {
            let (w, l) = (b.s[0] - 2. * u, b.s[1] - 2. * u);
            if w > 0. && l > 0. {
                v += w * l * b.h;
                a += 2. * (w + l) * b.h;
            }
        }
        (v, a, mouth)
    }
}

/// An extruded union of rectangles (height 30 unless set), bottom open, with 45 degree
/// chamfers of leg `c` on the top edges at given rectangle ends: (rect, side 0..4 = -x,+x,-y,+y).
#[derive(Clone)]
struct Arms {
    r: Vec<[f64; 4]>,
    h: f64,
    c: f64,
    ends: Vec<(usize, usize)>,
    side_open: bool,
}

impl Arms {
    fn skin(&self, u: f64) -> (f64, f64, f64) {
        let er: Vec<[f64; 4]> = self.r.iter().map(|q| [q[0] + u, q[1] + u, q[2] - u, q[3] - u]).collect();
        let (area, per) = rects(&er);
        let h = self.h - u;
        let c = self.c - LOSS * u;
        let mut v = area * h;
        let mut a = 2. * area + per * h;
        for &(i, side) in &self.ends {
            let q = er[i];
            let len = if side < 2 { q[3] - q[1] } else { q[2] - q[0] };
            if len > 0. && q[2] > q[0] && q[3] > q[1] && c > 0. {
                v -= c * c / 2. * len;
                a -= LOSS * c * len + c * c;
            }
        }
        (v, a, area)
    }
}

#[derive(Clone)]
enum Hand {
    F(Frustum),
    A(Arms),
    Notch(f64, usize),
    Plate,
    TopBevel,
    Pyramid,
    Bevel(Option<Bx>, Option<Bx>), // F7: rib (as a box on top) or pocket
    Fixed(f64, f64),
    None,
}

impl Hand {
    fn skin(&self, u: f64) -> (f64, f64, f64) {
        match self {
            Hand::F(f) => f.skin(u),
            Hand::A(a) => a.skin(u),
            Hand::Notch(deg, caps) => {
                let caps = *caps;
                let m = (deg / 2.).to_radians().tan();
                let w = 60. - 2. * u;
                // the inner bottom edge, or the open side
                let depth = if caps == 0 { 60. - u } else { w };
                // half-width of the grown V at the inner top edge y = 30 - u
                let top = 22. * m + u * (m.hypot(1.) - m);
                let run = depth.min(top / m);
                let bottom = (top - depth * m).max(0.);
                let area = w * depth - (top + bottom) * run;
                let per = 2. * (w + depth - top - bottom) + 2. * run * m.hypot(1.);
                let h = 30. - (2 - caps) as f64 * u;
                let mouth = if caps == 0 { h * (w - 2. * bottom) } else { caps as f64 * area };
                (area * h, 2. * area + per * h, mouth)
            }
            Hand::Plate => {
                let (w, d, h) = (120. - 2. * u, 80. - 2. * u, 16. - u);
                let p = 30. + 2. * u;
                let mut v = w * d * h - p * p * 8.;
                let mut a = 2. * w * d + 2. * (w + d) * h + 4. * p * 8.;
                let kk: f64 = 1. / 3.;
                let s = kk.hypot(1.);
                let l = 8. - 2. * u;
                if l > 0. {
                    let rise = 12. - u * (kk + s - 1.);
                    let base = rise / kk;
                    v += l * base * rise / 2.;
                    a += base * rise + l * (rise + base * s - base);
                }
                (v, a, w * d)
            }
            Hand::TopBevel => {
                let (w, d, h) = (80. - 2. * u, 60. - 2. * u, 40. - u);
                let (bw, bl) = (24. - 2. * u, 16. - 2. * u);
                let mut v = w * d * h;
                let mut a = 2. * w * d + 2. * (w + d) * h;
                if bw > 0. && bl > 0. {
                    v += bw * bl * 12.;
                    a += 2. * (bw + bl) * 12.;
                    let c = 1. - LOSS * u;
                    if c > 0. {
                        v -= c * c / 2. * bl;
                        a -= LOSS * c * bl + c * c;
                    }
                }
                (v, a, w * d)
            }
            Hand::Pyramid => {
                let p = 60. - 2. * u;
                let h = 10. - u;
                let b = 40. - 2. * u * (SQRT_2 - 1.);
                (p * p * h + b * b * b / 6., 2. * p * p + 4. * p * h + b * b * (SQRT_2 - 1.), p * p)
            }
            Hand::Bevel(rib, pocket) => {
                let (w, d, h) = (80. - 2. * u, 60. - 2. * u, 40. - u);
                let c = (1. - LOSS * u).max(0.);
                let mut v = w * d * h - c * c / 2. * h;
                let mut a = 2. * (w * d - c * c / 2.) + 2. * (w + d) * h - LOSS * c * h;
                if let Some(b) = rib {
                    let (bw, bl) = (b.s[0] - 2. * u, b.s[1] - 2. * u);
                    if bw > 0. && bl > 0. {
                        v += bw * bl * b.h;
                        a += 2. * (bw + bl) * b.h;
                    }
                }
                if let Some(p) = pocket {
                    let (pw, pl) = (p.s[0] + 2. * u, p.s[1] + 2. * u);
                    v -= pw * pl * p.h;
                    a += 2. * (pw + pl) * p.h;
                }
                (v, a, w * d - c * c / 2.)
            }
            Hand::Fixed(..) | Hand::None => (f64::NAN, f64::NAN, f64::NAN),
        }
    }
    fn figures(&self, t: f64) -> [f64; 2] {
        if let Hand::Fixed(v, a) = self {
            return [*v, *a];
        }
        let (v0, a0, _) = self.skin(0.);
        let (v1, a1, mouth) = self.skin(t);
        [v0 - v1, a0 + a1 - 2. * mouth]
    }
}

// ---------------------------------------------------------------- the parts

fn draft_stock(c: &mut Ctx, base: [f64; 2], h: f64, k: f64) -> ItemId {
    let b = c.rect(0., [0., 0.], base, h);
    if k != 0. {
        c.d.set_extrude_draft(b, k.atan().to_degrees()).unwrap();
    }
    b
}

/// Stocks of the generated matrix: (frustum hand, the body).
fn gen_stock(c: &mut Ctx, stock: &str) -> (Frustum, ItemId) {
    let f = |w, d, k| Frustum { w, d, h: 40., k, bosses: vec![], pockets: vec![], islands: vec![], flush: vec![] };
    if let Some(deg) = stock.strip_prefix("draft") {
        let deg: f64 = deg.parse().unwrap();
        let k = deg.to_radians().tan();
        let b = draft_stock(c, [160., 140.], 40., k);
        return (f(160., 140., [k; 4]), b);
    }
    match stock {
        "loft" => {
            let a = c.rect_sk(0., [0., 0.], [160., 140.]);
            let t = c.rect_sk(40., [0., 0.], [144., 126.]);
            let b = c.d.loft(&[a, t]).unwrap();
            (f(160., 140., [0.2, 0.2, 0.175, 0.175]), b)
        }
        "wedge" => {
            // the XZ plane's v is -Z
            let b = c.poly(Plane::Xz, [0., -70., 0.], &[[-80., 0.], [80., 0.], [70., -40.], [-70., -40.]], 140.);
            (f(160., 140., [0.25, 0.25, 0., 0.]), b)
        }
        other => panic!("no stock {other}"),
    }
}

fn bx(c: [f64; 2], s: [f64; 2], h: f64) -> Bx {
    Bx { c, s, h }
}

/// `stock_layout` (e.g. draft30_four, wedge_neck, draft5_pockets_12_10).
fn gen_part(c: &mut Ctx, name: &str, picks: &mut Vec<FacePick>) -> (Hand, ItemId) {
    let (stock, layout) = name.split_once('_').unwrap();
    let (mut hand, mut body) = gen_stock(c, stock);
    let kx = hand.k[1];
    let rib = |c: &mut Ctx, body| c.rib(body, &[[-8., 40.], [-8., 52.], [8., 52.], [8., 40.]], 8.);
    picks.push(c.pick([0., 0., 0.], [0., 0., -1.]));
    match layout {
        "one" => {
            body = rib(c, body);
            hand.bosses.push(bx([0., 0.], [16., 8.], 12.));
        }
        "touch" => {
            body = c.step(body, 40., [-6., 0.], [12., 8.], 12., false);
            body = c.step(body, 40., [6., 0.], [12., 8.], 12., false);
            hand.bosses.push(bx([0., 0.], [24., 8.], 12.));
        }
        "neck" => {
            body = rib(c, body);
            hand.bosses.push(bx([0., 0.], [16., 8.], 12.));
            for y in [-8., 8.] {
                body = c.step(body, 40., [-30., y], [12., 12.], 10., true);
                hand.pockets.push(bx([-30., y], [12., 12.], 10.));
            }
        }
        "four" => {
            body = rib(c, body);
            hand.bosses.push(bx([0., 0.], [16., 8.], 12.));
            body = c.step(body, 40., [10., -22.], [4., 8.], 8., false);
            hand.bosses.push(bx([10., -22.], [4., 8.], 8.));
            body = c.step(body, 40., [26., 22.], [12., 6.], 14., false);
            hand.bosses.push(bx([26., 22.], [12., 6.], 14.));
            body = c.step(body, 40., [-30., 10.], [14., 14.], 9., true);
            hand.pockets.push(bx([-30., 10.], [14., 14.], 9.));
        }
        "island" => {
            body = c.step(body, 40., [0., 0.], [80., 54.], 16., true);
            hand.pockets.push(bx([0., 0.], [80., 54.], 16.));
            body = c.step(body, 24., [0., 0.], [16., 8.], 9., false);
            hand.islands.push((bx([0., 0.], [16., 8.], 9.), 16.));
        }
        "flush" | "flushin" => {
            // a boss whose +x face stands on the top edge of the leaning +x side (or 0.01 in)
            let inset = if layout == "flush" { 0. } else { 0.01 };
            let x = 70. - 40. * kx - inset;
            body = c.step(body, 40., [x, 0.], [20., 8.], 12., false);
            if inset == 0. {
                hand.flush.push(bx([x, 0.], [20., 8.], 12.));
            } else {
                hand.bosses.push(bx([x, 0.], [20., 8.], 12.)); // valid only while 0.01 strip stays (no hand past it)
            }
        }
        l if l.starts_with("pockets") => {
            // pockets_<depth1>_<depth2>[_<xwidth2>]: two pockets 12 x 12 at (-30, -8) and (-30, 8)
            let v: Vec<f64> = l.split('_').skip(1).map(|s| s.parse().unwrap()).collect();
            let w2 = v.get(2).copied().unwrap_or(12.);
            body = c.step(body, 40., [-30., -8.], [12., 12.], v[0], true);
            hand.pockets.push(bx([-30., -8.], [12., 12.], v[0]));
            body = c.step(body, 40., [-30., 8.], [w2, 12.], v[1], true);
            hand.pockets.push(bx([-30., 8.], [w2, 12.], v[1]));
        }
        other => panic!("no layout {other}"),
    }
    (Hand::F(hand), body)
}

fn arms_part(c: &mut Ctx, name: &str, picks: &mut Vec<FacePick>) -> (Hand, ItemId) {
    // <letter><count>[_c<leg>][_side]
    let mut it = name.split('_');
    let head = it.next().unwrap();
    let letter = &head[..1];
    let count: usize = head[1..].parse().unwrap();
    let mut leg = 2.;
    let mut side = false;
    for w in it {
        if let Some(l) = w.strip_prefix('c') {
            leg = l.parse().unwrap();
        } else if w == "side" {
            side = true;
        }
    }
    // rectangles, chamfer ends (rect, side), the edge points of those ends, the open pick
    let (r, ends, edges, open, side_pick): (Vec<[f64; 4]>, Vec<(usize, usize)>, Vec<[f64; 3]>, [f64; 3], ([f64; 3], [f64; 3])) = match letter {
        "L" => (
            vec![[0., 0., 60., 24.], [0., 0., 16., 60.]],
            vec![(0, 1), (1, 3)],
            vec![[60., 12., 30.], [8., 60., 30.]],
            [30., 12., 0.],
            ([30., 0., 15.], [0., -1., 0.]),
        ),
        "T" => (
            vec![[-40., 16., 40., 40.], [-8., -24., 8., 40.]],
            vec![(0, 1), (0, 0), (1, 2)],
            vec![[40., 28., 30.], [-40., 28., 30.], [0., -24., 30.]],
            [0., 28., 0.],
            ([0., 40., 15.], [0., 1., 0.]),
        ),
        "U" => (
            vec![[-40., -30., 40., -6.], [-40., -30., -24., 30.], [24., -30., 40., 30.]],
            vec![(2, 3), (1, 3), (0, 2)],
            vec![[32., 30., 30.], [-32., 30., 30.], [0., -30., 30.]],
            [0., -18., 0.],
            ([0., -30., 15.], [0., -1., 0.]),
        ),
        "X" => (
            vec![[-40., -12., 40., 12.], [-8., -40., 8., 40.]],
            vec![(1, 3), (1, 2), (0, 1)],
            vec![[0., 40., 30.], [0., -40., 30.], [40., 0., 30.]],
            [-30., 0., 0.],
            ([-40., 0., 15.], [-1., 0., 0.]),
        ),
        other => panic!("no arms {other}"),
    };
    let sk = c.d.add_sketch_placed(Plane::Xy, c.o, [0.; 3]).unwrap();
    // outline of the union, counter-clockwise
    let pts: Vec<[f64; 2]> = match letter {
        "L" => vec![[0., 0.], [60., 0.], [60., 24.], [16., 24.], [16., 60.], [0., 60.]],
        "T" => vec![[-40., 16.], [-8., 16.], [-8., -24.], [8., -24.], [8., 16.], [40., 16.], [40., 40.], [-40., 40.]],
        "U" => vec![[-40., -30.], [40., -30.], [40., 30.], [24., 30.], [24., -6.], [-24., -6.], [-24., 30.], [-40., 30.]],
        _ => vec![
            [-40., -12.], [-8., -12.], [-8., -40.], [8., -40.], [8., -12.], [40., -12.], [40., 12.], [8., 12.], [8., 40.],
            [-8., 40.], [-8., 12.], [-40., 12.],
        ],
    };
    let k = c.k;
    let q: Vec<[f64; 2]> = pts.iter().map(|p| [k * p[0], k * p[1]]).collect();
    c.d.sketch_add(sk, Outline::Path { start: q[0], segments: q[1..].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
    let b = c.d.extrude(sk, k * 30.).unwrap();
    let body = c.chamfer(b, leg, &edges[..count]);
    if side {
        picks.push(c.pick(side_pick.0, side_pick.1));
    } else {
        picks.push(c.pick(open, [0., 0., -1.]));
    }
    let hand = if side {
        Hand::None
    } else {
        Hand::A(Arms { r, h: 30., c: leg, ends: ends[..count].to_vec(), side_open: false })
    };
    (hand, body)
}

fn pyramid(c: &mut Ctx, half_y: f64) -> ItemId {
    // a 40 x (2 half_y) block of 20, cut by four planes through (0, 0, 20), on a 60 x 60 x 10 plinth
    let mut body = c.rect(0., [0., 0.], [40., 2. * half_y], 20.);
    for sign in [1., -1.] {
        // XZ cuts (x, -z)
        let mut p = vec![[sign * 20., 0.], [sign * 25., 0.], [sign * 25., -25.], [0., -25.], [0., -20.]];
        if sign < 0. {
            p.reverse();
        }
        let t = c.poly(Plane::Xz, [0., -25., 0.], &p, 50.);
        body = c.cut(body, t);
        // YZ cuts: u = -Z, v = +Y
        let mut p = vec![[0., sign * half_y], [0., sign * (half_y + 5.)], [-25., sign * (half_y + 5.)], [-25., 0.], [-20., 0.]];
        if sign < 0. {
            p.reverse();
        }
        let t = c.poly(Plane::Yz, [-25., 0., 0.], &p, 50.);
        body = c.cut(body, t);
    }
    let plinth = c.rect(-10., [0., 0.], [60., 60.], 10.);
    c.union(plinth, body)
}

/// The parts of review DV's probe (`probes/review_dv.rs`), for the ten rows of N-737 (c).
fn dv_part(c: &mut Ctx, name: &str, picks: &mut Vec<FacePick>) -> ItemId {
    picks.push(c.pick([0., -35., 0.], [0., 0., -1.]));
    let single_base = |c: &mut Ctx, s: f64| {
        let x = 80. - 40. * s;
        c.poly(Plane::Xz, [0., -70., 0.], &[[-80., 0.], [80., 0.], [x, -40.], [-80., -40.]], 140.)
    };
    let minimum = |c: &mut Ctx| {
        let base = single_base(c, 0.25);
        let tool = c.rect(40., [70. - 75., 35.], [150., 70.], 12.);
        c.union(base, tool)
    };
    let draft_base = |c: &mut Ctx| draft_stock(c, [160., 140.], 40., 0.25);
    match name {
        "dv-draft" => {
            let b = draft_base(c);
            c.step(b, 40., [60., 0.], [20., 8.], 12., false)
        }
        "dv-twocorner" => {
            let b = draft_base(c);
            c.step(b, 40., [60., 50.], [20., 20.], 12., false)
        }
        "dv-outward" => {
            let base = c.poly(Plane::Xz, [0., -70., 0.], &[[-80., 0.], [70., 0.], [80., -40.], [-80., -40.]], 140.);
            c.step(base, 40., [0., 35.], [160., 70.], 12., false)
        }
        "dv-cutstep" => {
            let base = single_base(c, 0.25);
            let tool = c.rect(41., [-5.5, 35.5], [151., 71.], -11.);
            c.cut(base, tool)
        }
        "dv-chamfercorner" => {
            let b = minimum(c);
            c.chamfer(b, 2., &[[70., -35., 40.]])
        }
        "dv-minimum" => minimum(c),
        other => panic!("no dv part {other}"),
    }
}

/// The body and openings of a named part at unit placement, with its hand figures.
fn part(c: &mut Ctx, name: &str) -> (Hand, ItemId, Vec<FacePick>) {
    let mut picks = vec![];
    let (hand, body) = match name {
        n if n.starts_with("dv-") => {
            let b = dv_part(c, n, &mut picks);
            (Hand::None, b)
        }
        n if n.starts_with("draft") || n.starts_with("loft_") || n.starts_with("wedge_") => gen_part(c, n, &mut picks),
        n if ["L", "T", "U", "X"].contains(&&n[..1]) && n[1..2].parse::<u8>().is_ok() => arms_part(c, n, &mut picks),
        n if n.starts_with("notch") => {
            // notch<deg>_cap<1|2> or notch<deg>_side
            let (d, rest) = n[5..].split_once('_').unwrap();
            let deg: f64 = d.parse().unwrap();
            let caps = match rest {
                "cap1" => 1,
                "cap2" => 2,
                _ => 0,
            };
            let a = 22. * (deg / 2.).to_radians().tan();
            let sk = c.d.add_sketch_placed(Plane::Xy, c.o, [0.; 3]).unwrap();
            let k = c.k;
            let p: Vec<[f64; 2]> = [[-30., -30.], [30., -30.], [30., 30.], [a, 30.], [0., 8.], [-a, 30.], [-30., 30.]]
                .iter()
                .map(|q| [k * q[0], k * q[1]])
                .collect();
            c.d.sketch_add(sk, Outline::Path { start: p[0], segments: p[1..].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
            let b = c.d.extrude(sk, k * 30.).unwrap();
            if caps == 0 {
                picks.push(c.pick([0., -30., 15.], [0., -1., 0.]));
            } else {
                picks.push(c.pick([0., -20., 30.], [0., 0., 1.]));
                if caps == 2 {
                    picks.push(c.pick([0., -20., 0.], [0., 0., -1.]));
                }
            }
            (Hand::Notch(deg, caps), b)
        }
        "plate" => {
            let b = c.rect(0., [0., 0.], [120., 80.], 16.);
            let b = c.step(b, 16., [-30., 0.], [30., 30.], 8., true);
            let b = c.rib(b, &[[10., 16.], [10., 28.], [46., 16.]], 8.);
            picks.push(c.pick([0., 0., 0.], [0., 0., -1.]));
            (Hand::Plate, b)
        }
        "f6" => {
            let b = c.rect(-20., [0., 0.], [80., 60.], 40.);
            let b = c.step(b, 20., [0., 0.], [24., 16.], 12., false);
            let b = c.chamfer(b, 1., &[[12., 0., 32.]]);
            picks.push(c.pick([0., 0., -20.], [0., 0., -1.]));
            (Hand::TopBevel, b)
        }
        _ if name == "f8_pyramid" || name.starts_with("pyr") => {
            let hy: f64 = if name == "f8_pyramid" { 20. } else { name[3..].parse().unwrap() };
            let b = pyramid(c, hy);
            picks.push(c.pick([0., 0., -10.], [0., 0., -1.]));
            (if hy == 20. { Hand::Pyramid } else { Hand::None }, b)
        }
        "f7_pocket" | "f7_rib" => {
            let b = c.rect(-20., [0., 0.], [80., 60.], 40.);
            let b = c.chamfer(b, 1., &[[40., 30., 0.]]);
            picks.push(c.pick([0., 0., -20.], [0., 0., -1.]));
            if name == "f7_pocket" {
                let b = c.step(b, 20., [0., 0.], [24., 16.], 12., true);
                (Hand::Bevel(None, Some(bx([0., 0.], [24., 16.], 12.))), b)
            } else {
                let b = c.rib(b, &[[-10., 20.], [-10., 32.], [10., 32.], [10., 20.]], 12.);
                (Hand::Bevel(Some(bx([0., 0.], [20., 12.], 12.)), None), b)
            }
        }
        other => panic!("no part {other}"),
    };
    (hand, body, picks)
}

/// Mirror (deg < 0) or turn about `axis` and move along X, as the stock and its picks.
fn moved(solid: Solid, axis: usize, deg: f64, x: f64) -> Solid {
    let (tag, inner) = match solid {
        Solid::Tagged { solid, tag } => (Some(tag), *solid),
        s => (None, s),
    };
    let Solid::Shell { solid: mut stock, thickness, mut open } = inner else { panic!("not a shell") };
    if deg < 0. {
        let plane = [Plane3::Yz, Plane3::Xz, Plane3::Xy][axis];
        stock = Box::new(Solid::Mirror { solid: stock, plane, offset: 0., keep: false });
        for p in open.iter_mut() {
            p.point[axis] = -p.point[axis];
            p.normal[axis] = -p.normal[axis];
        }
    }
    if deg > 0. || x != 0. {
        let mut rotation = [0.; 3];
        if deg > 0. {
            rotation[axis] = deg;
        }
        let position = [x, 0., 0.];
        let m = placement_matrix(position, rotation);
        let apply = |v: [f64; 3], w: f64| m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2] + r[3] * w);
        for p in open.iter_mut() {
            p.point = apply(p.point, 1.);
            p.normal = apply(p.normal, 0.);
        }
        stock = Box::new(Solid::Placed { solid: stock, position, rotation });
    }
    let shell = Solid::Shell { solid: stock, thickness, open };
    match tag {
        Some(tag) => Solid::Tagged { solid: Box::new(shell), tag },
        None => shell,
    }
}

fn cpu() -> f64 {
    let mut ru: [i64; 18] = [0; 18];
    extern "C" {
        fn getrusage(who: i32, usage: *mut i64) -> i32;
    }
    unsafe { getrusage(0, ru.as_mut_ptr()) };
    (ru[0] as f64 + (ru[1] & 0xffff_ffff) as f64 * 1e-6) + (ru[2] as f64 + (ru[3] & 0xffff_ffff) as f64 * 1e-6)
}

fn fixed_hand(name: &str, wall: f64) -> Option<[f64; 2]> {
    // review DV's own plane figures (r2/tables/compare.tsv) for its parts
    let table: &[(&str, f64, f64, f64)] = &[
        ("dv-draft", 0.05, 2026.345580, 81084.744618),
        ("dv-draft", 1., 39875.113621, 80367.937879),
        ("dv-twocorner", 0.05, 2040.737913, 81660.438376),
        ("dv-twocorner", 1., 40160.216035, 80938.320894),
        ("dv-twocorner", 5.9, 217647.708540, 77407.746707),
        ("dv-twocorner", 9.9, 340066.789327, 74766.619726),
        ("dv-outward", 11.9, 505567.505461, 91897.917167),
        ("dv-cutstep", 5.9, 233074.141939, 83514.835835),
        ("dv-cutstep", 9.9, 364002.977327, 80563.884423),
        ("dv-chamfercorner", 5.9, 268704.319119, 94636.358599),
        ("dv-chamfercorner", 11.9, 491212.032515, 89703.262049),
        ("dv-minimum", 5., 231162.236293733750, 95484.993900375397),
    ];
    table.iter().find(|r| r.0 == name && (r.1 - wall).abs() < 1e-12).map(|r| [r.2, r.3])
}

#[test]
fn review_dz_rows() {
    let list = std::env::var("REVIEW_DZ_LIST").expect("REVIEW_DZ_LIST");
    let out = std::env::var("REVIEW_DZ_OUT").expect("REVIEW_DZ_OUT");
    let mut tsv = std::fs::File::create(&out).unwrap();
    writeln!(
        tsv,
        "part\twall\taxis\tdeg\tscale\tx\tentry\tresult\troute\trawV\trawA\twrittenV\twrittenA\tstepV\tstepA\thandV\thandA\tinV\tinA\tcx\tcy\tcz\tcpu_s\tsentence"
    )
    .unwrap();
    let text = std::fs::read_to_string(&list).unwrap();
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).take(20000) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let name = w[0];
        let mut wall: f64 = w[1].parse().unwrap();
        if name.starts_with("f7") && (wall - 1.7071067712).abs() < 1e-9 {
            wall = 1. / (2. - SQRT_2) - 1e-8;
        }
        let axis: usize = w[2].parse().unwrap();
        let deg: f64 = w[3].parse().unwrap();
        let scale: f64 = w[4].parse().unwrap();
        let x: f64 = w[5].parse().unwrap();
        // a negative distance: drawn there (sketches placed out), not moved
        let (x, drawn) = if x < 0. { (0., -x) } else { (x, 0.) };
        let xin = w[5];
        let entries: Vec<&str> = w.get(6).map(|e| e.split(',').collect()).unwrap_or(vec!["new", "cmd", "mesh"]);
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut c = Ctx { d: Document::new(), k: scale, o: [drawn, 0., 0.] };
            let (hand, body, picks) = part(&mut c, name);
            let id = c.d.shell_faces(body, scale * wall, picks).unwrap();
            (hand, c.d.tagged_solid_of(id).unwrap())
        }));
        let Ok((hand, recipe)) = made else {
            writeln!(tsv, "{name}\t{wall}\t{axis}\t{deg}\t{scale}\t{xin}\t-\tno-document").unwrap();
            continue;
        };
        let unit = fixed_hand(name, wall).unwrap_or_else(|| hand.figures(wall));
        let h = [unit[0] * scale.powi(3), unit[1] * scale * scale];
        let recipe = moved(recipe, axis, deg, x);
        for entry in &entries {
            let mut engine = match *entry {
                "new" => MeshEngine::new(),
                "cmd" => MeshEngine::for_command(),
                _ => MeshEngine::mesh_only(),
            };
            let t0 = cpu();
            let r = engine.build_within(&recipe, Duration::from_secs(120));
            let dt = cpu() - t0;
            let head = format!("{name}\t{wall}\t{axis}\t{deg}\t{scale}\t{xin}\t{entry}");
            match r {
                Err(e) => {
                    writeln!(tsv, "{head}\trefused\t-\t\t\t\t\t\t\t{}\t{}\t\t\t\t\t\t{dt:.6}\t{}", h[0], h[1], e.message.replace(['\t', '\n'], " ")).unwrap();
                }
                Ok(m) => {
                    let rd = [m.shown_volume(0.), m.shown_area(0.)];
                    let steps = rd.map(|b| shown_step(b.error));
                    let wr = rd.map(|b| b.readable(None));
                    let wtxt = wr.map(|v| v.map(|v| format!("{v:.3}")).unwrap_or("withheld".into()));
                    let inside = |i: usize| match wr[i] {
                        Some(v) if h[i].is_finite() => {
                            let v: f64 = format!("{v:.3}").parse().unwrap();
                            if (v - h[i]).abs() <= steps[i] + 1e-9 { "in" } else { "OUT" }
                        }
                        Some(_) => "nohand",
                        None => "withheld",
                    };
                    let route = if m.exact { "exact" } else { "tri" };
                    writeln!(
                        tsv,
                        "{head}\tbuilt\t{route}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{dt:.6}\t-",
                        m.volume,
                        m.area,
                        wtxt[0],
                        wtxt[1],
                        steps[0],
                        steps[1],
                        h[0],
                        h[1],
                        inside(0),
                        inside(1),
                        m.centre[0],
                        m.centre[1],
                        m.centre[2]
                    )
                    .unwrap();
                }
            }
            tsv.flush().unwrap();
        }
    }
}

/// Item 7's document: the L of the changelog, saved for the window.
#[test]
fn review_dz_save() {
    let Ok(dir) = std::env::var("REVIEW_DZ_SAVE") else { return };
    for (name, wall) in [("L1", 8.5), ("L1", 4.)] {
        let mut c = Ctx { d: Document::new(), k: 1., o: [0.; 3] };
        let (hand, body, picks) = part(&mut c, name);
        c.d.shell_faces(body, wall, picks).unwrap();
        let path = format!("{dir}/{name}-{wall}.solid.unchecked");
        c.d.save(std::path::Path::new(&path)).unwrap();
        println!("saved {path} hand {:?}", hand.figures(wall));
    }
}

/// Item 5's picks: a recovered part placed 1 km out (its body moved by its position), a Hole
/// on a face of the cavity and a Chamfer on an edge of the opening after the Shell.
#[test]
fn review_dz_picks() {
    let Ok(out) = std::env::var("REVIEW_DZ_PICKS") else { return };
    let mut tsv = std::fs::File::create(&out).unwrap();
    writeln!(tsv, "part\twall\tx\tstep\tresult\troute\trawV\trawA\twrittenV\tstepV\thandShellV\tcx\tcy\tcz\tsentence").unwrap();
    // (part, wall, hole point on the cavity face, its normal out of the material, chamfer edge point or none)
    let rows: [(&str, f64, [f64; 3], [f64; 3], Option<[f64; 3]>); 5] = [
        ("L1", 8.5, [30., 12., 21.5], [0., 0., -1.], Some([8.5, 12., 0.])),
        ("T2", 8.5, [0., 28., 21.5], [0., 0., -1.], Some([-31.5, 28., 0.])),
        ("U1", 8.5, [0., -18., 21.5], [0., 0., -1.], Some([31.5, -18., 0.])),
        ("draft5_one", 4.05, [-50., 30., 35.95], [0., 0., -1.], None),
        ("notch10_cap1", 4., [-20., -20., 4.], [0., 0., 1.], Some([-26., 0., 30.])),
    ];
    for (name, wall, hp, hn, edge) in rows {
        for x in [0., 1e6] {
            // drawn there: every sketch, chamfer point and pick moved by x
            let mut c = Ctx { d: Document::new(), k: 1., o: [x, 0., 0.] };
            let (hand, body, picks) = part(&mut c, name);
            let shell = c.d.shell_faces(body, wall, picks).unwrap();
            let base = hand.figures(wall)[0];
            let mut ids = vec![("shell", Some(shell))];
            let hole = c.d.hole(shell, 2., Some(1.), FacePick { point: [hp[0] + x, hp[1], hp[2]], normal: hn });
            ids.push(("hole", hole));
            if let Some(e) = edge {
                // a second document: the chamfer alone on the shell
                let mut c2 = Ctx { d: Document::new(), k: 1., o: [x, 0., 0.] };
                let (_, body2, picks2) = part(&mut c2, name);
                let shell2 = c2.d.shell_faces(body2, wall, picks2).unwrap();
                let ch = c2.d.chamfer(shell2, 1., vec![[e[0] + x, e[1], e[2]]]);
                let label = "chamfer";
                match ch.and_then(|id| c2.d.tagged_solid_of(id)) {
                    None => writeln!(tsv, "{name}\t{wall}\t{x}\t{label}\tno-document").unwrap(),
                    Some(s) => write_one(&mut tsv, name, wall, x, label, &s, base),
                }
            }
            for (label, id) in ids {
                match id.and_then(|id| c.d.tagged_solid_of(id)) {
                    None => writeln!(tsv, "{name}\t{wall}\t{x}\t{label}\tno-document").unwrap(),
                    Some(s) => write_one(&mut tsv, name, wall, x, label, &s, base),
                }
            }
        }
    }
}

fn write_one(tsv: &mut std::fs::File, name: &str, wall: f64, x: f64, label: &str, s: &Solid, base: f64) {
    match MeshEngine::new().build_within(s, Duration::from_secs(120)) {
        Err(e) => writeln!(tsv, "{name}\t{wall}\t{x}\t{label}\trefused\t\t\t\t\t\t{base}\t\t\t\t{}", e.message).unwrap(),
        Ok(m) => {
            let b = m.shown_volume(0.);
            let st = shown_step(b.error);
            let w = b.readable(None).map(|v| format!("{v:.3}")).unwrap_or("withheld".into());
            writeln!(
                tsv,
                "{name}\t{wall}\t{x}\t{label}\tbuilt\t{}\t{:?}\t{:?}\t{w}\t{st}\t{base}\t{:?}\t{:?}\t{:?}\t-",
                if m.exact { "exact" } else { "tri" },
                m.volume,
                m.area,
                m.centre[0],
                m.centre[1],
                m.centre[2]
            )
            .unwrap()
        }
    }
    tsv.flush().unwrap();
}
