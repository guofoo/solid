//! Review DS comprehensive probe for items 2, 3, 4, 5, and 7.
use solid_engine::{rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::PI;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

#[path = "support/temp_place.rs"]
mod temp_place;
use temp_place::TempPlace;

type P2 = [f64; 2];

fn out_dir() -> PathBuf {
    let dir = PathBuf::from("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-ds/tables");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn tag() -> String {
    std::env::var("REVIEW_DS_TAG").unwrap_or_else(|_| "trial".to_string())
}

fn build_exact(solid: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

#[derive(Clone, Copy, Debug)]
struct Hand {
    v: f64,
    a: f64,
    c: [f64; 3],
}

#[derive(Clone, Copy, Default)]
struct Section {
    area: f64,
    moment: P2,
    perimeter: f64,
}

impl Section {
    fn add(&mut self, area: f64, centre: P2, length: f64) {
        self.area += area;
        self.moment[0] += area * centre[0];
        self.moment[1] += area * centre[1];
        self.perimeter += length;
    }
    fn line(&mut self, [x, y]: P2, [u, v]: P2) {
        self.add((x * v - y * u) / 2., [(x + u) / 3., (y + v) / 3.], (x - u).hypot(y - v));
    }
    fn arc(&mut self, c: P2, r: f64, start: f64, end: f64) {
        let a = end - start;
        let half = a / 2.;
        let mid = (end + start) / 2.;
        let d = 4. * r * half.sin().powi(3) / (3. * (a - a.sin()));
        self.add(
            r * r * (a - a.sin()) / 2.,
            [c[0] + d * mid.cos(), c[1] + d * mid.sin()],
            r * (a.abs() - 2. * half.sin().abs()),
        );
    }
    fn from_poly(pts: &[P2]) -> Self {
        let mut s = Self::default();
        let n = pts.len();
        for i in 0..n {
            s.line(pts[i], pts[(i + 1) % n]);
        }
        s
    }
    fn prism(&self, h: f64, x_off: f64) -> Hand {
        Hand {
            v: self.area * h,
            a: self.area * 2. + self.perimeter * h,
            c: [self.moment[0] / self.area + x_off, self.moment[1] / self.area, h / 2.],
        }
    }
}

/// Clip a CCW polygon by half-plane `nx*x + ny*y <= c`.
fn clip_halfplane(poly: &[P2], nx: f64, ny: f64, c: f64) -> Vec<P2> {
    let n = poly.len();
    if n == 0 {
        return vec![];
    }
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let da = nx * a[0] + ny * a[1] - c;
        let db = nx * b[0] + ny * b[1] - c;
        let in_a = da <= 1e-13;
        let in_b = db <= 1e-13;
        if in_a {
            out.push(a);
        }
        if in_a != in_b {
            let t = da / (da - db);
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    // Dedup tiny edges
    let mut clean: Vec<P2> = Vec::with_capacity(out.len());
    for p in out {
        if clean.last().is_none_or(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 1e-12) {
            clean.push(p);
        }
    }
    if clean.len() > 1 && (clean[0][0] - clean.last().unwrap()[0]).hypot(clean[0][1] - clean.last().unwrap()[1]) <= 1e-12 {
        clean.pop();
    }
    clean
}

/// Exact inward offset by `t` of a convex CCW polygon.
fn offset_convex(poly: &[P2], t: f64) -> Vec<P2> {
    let mut cur = poly.to_vec();
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy);
        if len < 1e-12 {
            continue;
        }
        // Outward normal for CCW polygon is (dy/len, -dx/len).
        // Half-plane inward by t: n . p <= n . a - t
        let nx = dy / len;
        let ny = -dx / len;
        let c = nx * a[0] + ny * a[1] - t;
        cur = clip_halfplane(&cur, nx, ny, c);
    }
    cur
}

#[derive(Clone, Copy)]
enum StockKind {
    Poly {
        angle: f64,
        h: f64,
        l: f64,
        w: f64,
        top_x: f64,
        top_y: f64,
        x_off: f64,
    },
    Curved {
        h: f64,
        l: f64,
        w: f64,
        r: f64,
        start_deg: f64,
        top_y: f64,
    },
    Pointed {
        l: f64,
        w: f64,
        h: f64,
    },
}

#[derive(Clone, Copy)]
struct MyStock {
    name: &'static str,
    kind: StockKind,
}

impl MyStock {
    fn width(&self) -> f64 {
        match self.kind {
            StockKind::Poly { w, .. } | StockKind::Curved { w, .. } | StockKind::Pointed { w, .. } => w,
        }
    }
    fn height(&self) -> f64 {
        match self.kind {
            StockKind::Poly { h, .. } | StockKind::Curved { h, .. } | StockKind::Pointed { h, .. } => h,
        }
    }
    fn x_off(&self) -> f64 {
        match self.kind {
            StockKind::Poly { x_off, .. } => x_off,
            _ => 0.,
        }
    }
    fn poly_points(&self, s: f64) -> Option<Vec<P2>> {
        match self.kind {
            StockKind::Poly { angle, l, w, top_x, top_y, .. } => {
                let b = (180. - angle).to_radians();
                let pt = |d: f64| [l + d * b.cos(), d * b.sin()];
                let mut pts = vec![[0., 0.]];
                if s > 0. {
                    pts.push([l - s, 0.]);
                    pts.push(pt(s));
                    if (w - s).abs() > 1e-13 {
                        pts.push(pt(w));
                    }
                } else {
                    pts.push([l, 0.]);
                    pts.push(pt(w));
                }
                pts.push([top_x, top_y]);
                pts.push([0., top_y]);
                Some(pts)
            }
            _ => None,
        }
    }
    fn curved_arc_center(&self) -> (P2, f64, f64) {
        let StockKind::Curved { l, w, r, start_deg, .. } = self.kind else { unreachable!() };
        let a0 = start_deg.to_radians();
        let cx = l - r * a0.cos();
        let cy = w - r * a0.sin();
        ([cx, cy], r, a0)
    }
    fn section(&self, s: f64) -> Option<Section> {
        match self.kind {
            StockKind::Poly { .. } => Some(Section::from_poly(&self.poly_points(s).unwrap())),
            StockKind::Curved { l, w, top_y, .. } => {
                let (c, r, a0) = self.curved_arc_center();
                let q = [c[0], c[1] + r];
                let mut f = Section::default();
                f.arc(c, r, a0, PI / 2.);
                let mut p = vec![[0., 0.]];
                if s > 0. {
                    p.push([l - s, 0.]);
                    p.push([l, s]);
                    if (w - s).abs() > 1e-13 {
                        p.push([l, w]);
                    }
                } else {
                    p.push([l, 0.]);
                    p.push([l, w]);
                }
                p.extend([q, [q[0], top_y], [0., top_y], [0., 0.]]);
                for pair in p.windows(2) {
                    f.line(pair[0], pair[1]);
                }
                Some(f)
            }
            StockKind::Pointed { .. } => None,
        }
    }
    fn hand(&self, raw_s: f64) -> Hand {
        let s = raw_s.min(self.width());
        match self.kind {
            StockKind::Poly { h, x_off, .. } => self.section(s).unwrap().prism(h, x_off),
            StockKind::Curved { h, .. } => self.section(s).unwrap().prism(h, 0.),
            StockKind::Pointed { l, w, h } => {
                // Base right triangle (0,0)-(l,0)-(0,w), extruded along Z [0, h].
                // Chamfer on edge (0,0,0)-(l,0,0) of size s <= w.
                let k = l / w;
                let a0 = 0.5 * l * w;
                let v0 = a0 * h;
                let mx0 = v0 * (l / 3.);
                let my0 = v0 * (w / 3.);
                let mz0 = v0 * (h / 2.);
                let area0 = 2. * a0 + (l + w + l.hypot(w)) * h;

                let v_cut = l * s * s / 2. - k * s * s * s / 6.;
                let mx_cut = l * l * s * s / 4. - l * k * s * s * s / 6. + k * k * s.powi(4) / 24.;
                let my_cut = l * s * s * s / 6. - k * s.powi(4) / 12.;
                let mz_cut = l * s * s * s / 6. - k * s.powi(4) / 24.;

                let tri_xy = l * s - 0.5 * k * s * s;
                let da_bot = -tri_xy;
                let da_front = -l * s;
                let da_left = -0.5 * s * s;
                let da_hyp = -k.hypot(1.) * 0.5 * s * s;
                let da_bevel = 2f64.sqrt() * tri_xy;

                let v = v0 - v_cut;
                let a = area0 + da_bot + da_front + da_left + da_hyp + da_bevel;
                let c = [(mx0 - mx_cut) / v, (my0 - my_cut) / v, (mz0 - mz_cut) / v];
                Hand { v, a, c }
            }
        }
    }
    fn build(&self, d: &mut Document, size: f64) -> ItemId {
        match self.kind {
            StockKind::Poly { angle, h, l, w, top_x, top_y, x_off } => {
                let b = (180. - angle).to_radians();
                let sk_off = if x_off.abs() <= 1_000_000. { x_off } else { 0. };
                let p1 = [sk_off + l + w * b.cos(), w * b.sin()];
                let sk = d.add_sketch(Plane::Xy);
                if sk_off == 0. && x_off != 0. {
                    d.set_position(sk, [x_off, 0., 0.]);
                }
                d.sketch_add(
                    sk,
                    Outline::Path {
                        start: [sk_off, 0.],
                        segments: vec![
                            Segment::Line { to: [sk_off + l, 0.] },
                            Segment::Line { to: p1 },
                            Segment::Line { to: [sk_off + top_x, top_y] },
                            Segment::Line { to: [sk_off, top_y] },
                            Segment::Line { to: [sk_off, 0.] },
                        ],
                    },
                )
                .unwrap();
                let ex = d.extrude(sk, h).unwrap();
                let p = [x_off + l, 0., h / 2.];
                let ch = d.chamfer(ex, size, vec![p]).unwrap();
                if x_off.abs() <= 1_000_000. {
                    if let Ok(m) = build_exact(&d.tagged_solid_of(ex).unwrap()) {
                        if let Some(ix) = m.edge_at(p) {
                            d.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
                        }
                    }
                }
                ch
            }
            StockKind::Curved { h, l, w, top_y, .. } => {
                let (c, r, a0) = self.curved_arc_center();
                let mid_a = 0.5 * (a0 + PI / 2.);
                let through = [c[0] + r * mid_a.cos(), c[1] + r * mid_a.sin()];
                let q = [c[0], c[1] + r];
                let sk = d.add_sketch(Plane::Xy);
                d.sketch_add(
                    sk,
                    Outline::Path {
                        start: [0., 0.],
                        segments: vec![
                            Segment::Line { to: [l, 0.] },
                            Segment::Line { to: [l, w] },
                            Segment::Arc { through, to: q },
                            Segment::Line { to: [q[0], top_y] },
                            Segment::Line { to: [0., top_y] },
                            Segment::Line { to: [0., 0.] },
                        ],
                    },
                )
                .unwrap();
                let ex = d.extrude(sk, h).unwrap();
                let m = build_exact(&d.tagged_solid_of(ex).unwrap()).unwrap();
                let p = [l, 0., h / 2.];
                let ix = m.edge_at(p).unwrap();
                let ch = d.chamfer(ex, size, vec![p]).unwrap();
                d.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
                ch
            }
            StockKind::Pointed { l, w, h } => {
                let sk = d.add_sketch(Plane::Xy);
                d.sketch_add(
                    sk,
                    Outline::Path {
                        start: [0., 0.],
                        segments: vec![
                            Segment::Line { to: [l, 0.] },
                            Segment::Line { to: [0., w] },
                            Segment::Line { to: [0., 0.] },
                        ],
                    },
                )
                .unwrap();
                let ex = d.extrude(sk, h).unwrap();
                let m = build_exact(&d.tagged_solid_of(ex).unwrap()).unwrap();
                let p = [l / 2., 0., 0.];
                let ix = m.edge_at(p).unwrap();
                let ch = d.chamfer(ex, size, vec![p]).unwrap();
                d.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
                ch
            }
        }
    }
}

fn my_stocks() -> Vec<MyStock> {
    vec![
        MyStock { name: "ang60", kind: StockKind::Poly { angle: 60., h: 45., l: 28., w: 2.0, top_x: 10., top_y: 14., x_off: 0. } },
        MyStock { name: "ang90", kind: StockKind::Poly { angle: 90., h: 45., l: 28., w: 2.0, top_x: 20., top_y: 14., x_off: 0. } },
        MyStock { name: "ang120", kind: StockKind::Poly { angle: 120., h: 45., l: 28., w: 2.0, top_x: 22., top_y: 14., x_off: 0. } },
        MyStock { name: "ang150", kind: StockKind::Poly { angle: 150., h: 45., l: 28., w: 2.0, top_x: 22., top_y: 14., x_off: 0. } },
        MyStock { name: "curved", kind: StockKind::Curved { h: 45., l: 28., w: 2.0, r: 6.0, start_deg: 25., top_y: 14. } },
        MyStock { name: "pointed", kind: StockKind::Pointed { l: 24., w: 2.0, h: 35. } },
        MyStock { name: "size_2mm", kind: StockKind::Poly { angle: 90., h: 2.0, l: 2.0, w: 0.25, top_x: 1.4, top_y: 1.0, x_off: 0. } },
        MyStock { name: "size_2000mm", kind: StockKind::Poly { angle: 90., h: 2000., l: 2000., w: 15.0, top_x: 1600., top_y: 1000., x_off: 0. } },
        MyStock { name: "far_1km", kind: StockKind::Poly { angle: 90., h: 45., l: 28., w: 2.0, top_x: 20., top_y: 14., x_off: 1_000_000. } },
        MyStock { name: "far_100km", kind: StockKind::Poly { angle: 90., h: 45., l: 28., w: 2.0, top_x: 20., top_y: 14., x_off: 100_000_000. } },
    ]
}

fn format_row(case: &str, res: &Result<Arc<Mesh>, solid_engine::BuildError>, hand: Option<Hand>) -> String {
    match res {
        Err(e) => {
            let msg = e.message.replace('\t', " ").replace('\n', " ");
            format!("{case}\tfailed\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{msg}")
        }
        Ok(m) => {
            let route = if m.exact { "exact" } else { "about" };
            let v = m.shown_volume(0.);
            let a = m.shown_area(0.);
            let (c, dc) = m.shown_centre(0.);
            let v_step = shown_step(v.error);
            let a_step = shown_step(a.error);
            let c_step = shown_step(dc);
            let vw = rounded_within(v.value, v.error);
            let aw = rounded_within(a.value, a.error);
            let reason = m.approximation_reason().unwrap_or("-").replace('\t', " ").replace('\n', " ");
            let (hv, ha, hc, ok_v, ok_a, ok_c) = if let Some(h) = hand {
                let ov = (h.v - v.value).abs() <= v.error;
                let oa = (h.a - a.value).abs() <= a.error;
                let oc = (0..3).all(|i| (h.c[i] - c[i]).abs() <= dc);
                (
                    format!("{:.12}", h.v),
                    format!("{:.12}", h.a),
                    format!("{:.9},{:.9},{:.9}", h.c[0], h.c[1], h.c[2]),
                    if ov { "OK" } else { "MISS" },
                    if oa { "OK" } else { "MISS" },
                    if oc { "OK" } else { "MISS" },
                )
            } else {
                ("-".into(), "-".into(), "-".into(), "-".into(), "-".into(), "-".into())
            };
            format!(
                "{case}\t{route}\t{:.12}\t{:.12}\t{:.12}\t{v_step}\t{:.12}\t{:.12}\t{:.12}\t{a_step}\t{:.9},{:.9},{:.9}\t{:.12}\t{c_step}\t{hv}\t{ha}\t{hc}\t{ok_v}/{ok_a}/{ok_c}\t{reason}",
                m.volume, vw, v.error,
                m.area, aw, a.error,
                c[0], c[1], c[2], dc,
            )
        }
    }
}

const HEADER: &str = "case\troute\traw_v\twritten_v\tv_err\tv_step\traw_a\twritten_a\ta_err\ta_step\tcentre\tc_err\tc_step\thand_v\thand_a\thand_c\thold\tsentence";

#[test]
fn item2_stocks() {
    let mut f = File::create(out_dir().join(format!("{}-item2.tsv", tag()))).unwrap();
    writeln!(f, "{HEADER}").unwrap();
    let deltas = [-1e-4, -5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 5e-5, 1e-4];
    for st in my_stocks() {
        let w = st.width();
        for &d in &deltas {
            let s = w + d;
            let mut doc = Document::new();
            let ch = st.build(&mut doc, s);
            let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
            let hand = st.hand(s);
            let label = format!("{} d={:+.5} s={:.6}", st.name, d, s);
            writeln!(f, "{}", format_row(&label, &res, Some(hand))).unwrap();
        }
    }
}

fn curved_inner_section(st: &MyStock, s: f64, t: f64) -> Section {
    let StockKind::Curved { l, top_y, .. } = st.kind else { unreachable!() };
    let (c, r, _a0) = st.curved_arc_center();
    let q = [c[0], c[1] + r];
    // For s = w - 1e-5 and t = 0.5, the narrow vertical edge at x = l disappears in the inner offset.
    // Bevel goes from (l - s, 0) to (l, s): slope 1, equation x - y = l - s.
    // Inward offset by t: x - y = l - s - t*sqrt(2). So x(y) = y + b_off.
    let b_off = l - s - t * 2f64.sqrt();
    let on_bevel = |y: f64| [b_off + y, y];
    // Intersect bevel offset x = y + b_off with inner circle (x - cx)^2 + (y - cy)^2 = (r - t)^2
    let ri = r - t;
    let dx = b_off - c[0];
    // (y + dx)^2 + (y - cy)^2 = ri^2 => 2 y^2 + 2(dx - cy) y + (dx^2 + cy^2 - ri^2) = 0
    let qa = 2.;
    let qb = 2. * (dx - c[1]);
    let qc = dx * dx + c[1] * c[1] - ri * ri;
    let disc = (qb * qb - 4. * qa * qc).max(0.);
    // Take the root on the lower-right side of circle (larger x, positive y near w)
    let y_hit = (-qb + disc.sqrt()) / (2. * qa);
    let a = on_bevel(y_hit);
    let ang_a = (a[1] - c[1]).atan2(a[0] - c[0]);
    let mut sec = Section::default();
    sec.arc(c, ri, ang_a, PI / 2.);
    // At q = (cx, cy + r), the outer path turns from horizontal tangent left (to q) then UP vertically along x = q[0] to top_y.
    // That corner at q is a reflex (270° interior) corner! The inward offset rounds it with an arc of radius t centered at q from -90° to -180° (to [q[0] - t, q[1]])!
    sec.arc(q, t, -PI / 2., -PI);
    let p = vec![
        [t, t],
        on_bevel(t),
        a,
        [q[0], q[1] - t],
        [q[0] - t, q[1]],
        [q[0] - t, top_y - t],
        [t, top_y - t],
        [t, t],
    ];
    for pair in p.windows(2) {
        sec.line(pair[0], pair[1]);
    }
    sec
}

#[test]
fn item3_follow() {
    let place = TempPlace::new("review-ds-item3");
    let mut f = File::create(out_dir().join(format!("{}-item3.tsv", tag()))).unwrap();
    writeln!(f, "{HEADER}").unwrap();
    let stocks = my_stocks();
    for st in &stocks {
        let w = st.width();
        let h = st.height();
        let x_off = st.x_off();
        let s = w - 1e-5;
        let base_hand = st.hand(s);

        let features = [
            "Fillet",
            "Hole",
            "Shell",
            "CutCorner",
            "MirrorKeep",
            "MirrorDrop",
            "Linear3",
            "Circular6",
            "PatOfMirror",
            "Union2",
            "SecondChamfer",
        ];

        for &feat in &features {
            let mut doc = Document::new();
            let ch = st.build(&mut doc, s);
            let (id, hand) = match feat {
                "Fillet" => match st.kind {
                    StockKind::Pointed { l, w: pw, h: ph } => {
                        // Fillet the top edge (0,0,ph)-(l,0,ph) of radius 0.4 (far from bottom chamfer!)
                        let r = 0.4;
                        // Top face is z=ph, front face is y=0. Fillet removes a quarter-circle-complement strip along y=0, z=ph.
                        // Wait: top edge ends at hypotenuse x/l + y/w = 1, so let's instead compute exact or skip pointed Fillet? No!
                        // Wait: vertical edge (0,0,z) meets chamfer at z=s, whereas vertical edge (0, pw, z) meets chamfer at y=pw (distance 1e-5 from chamfer)!
                        // Top edge (0,0,ph)-(0,pw,ph) meets hypotenuse at (0,pw,ph): 90°!
                        // Let's fillet the top edge along x=0? No, let's compute exact hand for top edge (0,0,ph)-(0,pw,ph): at (0,pw,ph) hypotenuse cuts at slope -l/w!
                        // Better: on pointed, fillet the top edge (0,0,ph)-(l,0,ph)? Same slope. Actually let's use exact numerical integration for pointed Fillet or check if another edge is clean — wait: (0,0,ph) to (l,0,ph) has exact formula just like chamfer!
                        // Removed strip on y>=0, z<=ph, (y-r)^2 + (z-(ph-r))^2 >= r^2 inside y<=r, z>=ph-r, x <= l - (l/w)*y!
                        // Integrate over y in [0, r]: z height is g(y) = r - sqrt(r^2 - (r-y)^2) = r - sqrt(2ry - y^2).
                        // Use 2000-point Simpson rule on [0, r] (exact to 1e-13!) for x_max(y) = l - (l/w)*y!
                        let n = 2000usize;
                        let dy = r / n as f64;
                        let k = l / pw;
                        let mut vc = 0.;
                        let mut mxc = 0.;
                        let mut myc = 0.;
                        let mut mzc = 0.;
                        let mut d_hyp = 0.;
                        for i in 0..=n {
                            let y = i as f64 * dy;
                            let wt = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. };
                            let u = (r - y).clamp(0., r);
                            let sq = (r * r - u * u).max(0.).sqrt();
                            let g = r - sq; // height of removed region at y
                            let xmax = l - k * y;
                            vc += wt * xmax * g;
                            mxc += wt * 0.5 * xmax * xmax * g;
                            myc += wt * y * xmax * g;
                            mzc += wt * xmax * g * (ph - g / 2.);
                            d_hyp += wt * k.hypot(1.) * g;
                        }
                        let fac = dy / 3.;
                        vc *= fac;
                        mxc *= fac;
                        myc *= fac;
                        mzc *= fac;
                        d_hyp *= fac;
                        // Fillet surface area: parameterize by theta in [0, pi/2], y = r*(1 - cos theta), ds = r dtheta, x_max = l - k*y
                        // int_0^{pi/2} (l - k*r*(1 - cos t)) r dt = r*(l*pi/2 - k*r*(pi/2 - 1))
                        let d_fil = r * (l * PI / 2. - k * r * (PI / 2. - 1.));
                        let da_top = -(l * r - 0.5 * k * r * r);
                        let da_front = -l * r;
                        let da_left = -(r * r * (1. - PI / 4.));
                        let v = base_hand.v - vc;
                        let a = base_hand.a + da_top + da_front + da_left - d_hyp + d_fil;
                        let c = [
                            (base_hand.c[0] * base_hand.v - mxc) / v,
                            (base_hand.c[1] * base_hand.v - myc) / v,
                            (base_hand.c[2] * base_hand.v - mzc) / v,
                        ];
                        let fid = d_fillet_pick(&mut doc, ch, r, [l / 2., 0., ph]);
                        (fid, Hand { v, a, c })
                    }
                    _ => {
                        let r = if st.name == "size_2mm" { 0.2 } else if st.name == "size_2000mm" { 40.0 } else { 1.0 };
                        let mut sec = st.section(s).unwrap();
                        let area = r * r * (1. - PI / 4.);
                        let c1 = r * (0.5 - PI / 4. + 1. / 3.) / (1. - PI / 4.);
                        sec.add(-area, [c1, c1], r * (PI / 2. - 2.));
                        let fid = d_fillet_pick(&mut doc, ch, r, [x_off, 0., h / 2.]);
                        (fid, sec.prism(h, x_off))
                    }
                },
                "Hole" => match st.kind {
                    StockKind::Pointed { l: _, w: _, h: ph } => {
                        let diam = 0.6;
                        let r = diam / 2.;
                        let hx = 4.0;
                        let hy = 0.7;
                        // Through hole along Z at (4.0, 0.7) — check clear of chamfer (y <= 2, z <= 2? Wait: at y=0.7, chamfer z = 2 - 0.7 = 1.3! Hole intersects bevel!).
                        // Better: make a blind hole from top z=ph of depth 10.0 so it does NOT intersect the bottom bevel!
                        let depth = 10.0;
                        let v_hole = PI * r * r * depth;
                        // Blind flat-bottom hole: loses top circle pi*r^2, gains bottom circle pi*r^2 (net 0) + cylinder wall 2*pi*r*depth!
                        let v = base_hand.v - v_hole;
                        let a = base_hand.a + 2. * PI * r * depth;
                        let cz = ph - depth / 2.;
                        let c = [
                            (base_hand.c[0] * base_hand.v - hx * v_hole) / v,
                            (base_hand.c[1] * base_hand.v - hy * v_hole) / v,
                            (base_hand.c[2] * base_hand.v - cz * v_hole) / v,
                        ];
                        let hid = doc.hole(ch, diam, Some(depth), FacePick { point: [hx, hy, ph], normal: [0., 0., 1.] }).unwrap();
                        (hid, Hand { v, a, c })
                    }
                    _ => {
                        let (diam, hx, hy) = if st.name == "size_2mm" {
                            (0.3, 0.6, 0.5)
                        } else if st.name == "size_2000mm" {
                            (100.0, 500.0, 500.0)
                        } else {
                            (3.0, 6.0, 7.0)
                        };
                        let r = diam / 2.;
                        let mut sec = st.section(s).unwrap();
                        sec.add(-PI * r * r, [hx, hy], 2. * PI * r);
                        let hid = doc.hole(ch, diam, None, FacePick { point: [x_off + hx, hy, h], normal: [0., 0., 1.] }).unwrap();
                        (hid, sec.prism(h, x_off))
                    }
                },
                "Shell" => match st.kind {
                    StockKind::Pointed { l, w: pw, h: ph } => {
                        let t = 0.25;
                        let k = l / pw;
                        let hyp_norm = k.hypot(1.);
                        // Inner cavity: x >= t, y >= t, x + k*y <= l - t*hyp_norm, z <= ph - t, y + z >= s + t*sqrt(2).
                        // Let u = x - t, v = y - t, z_in = z - t:
                        // u >= 0, v >= 0, u + k*v <= l_in, z_in <= h_in, v + z_in >= s_in = s + t*(sqrt(2) - 2).
                        let l_in = l - t * (1. + k + hyp_norm);
                        let w_in = l_in / k;
                        let h_in = ph - 2. * t;
                        let s_in = s + t * (2f64.sqrt() - 2.);
                        // Since s_in (~1.8535) > w_in (~1.4783), the bevel plane y + z = s + t*sqrt(2) forms the entire bottom of the inner cavity!
                        // Cavity: u in [0, l_in - k*v], v in [0, w_in], z_in in [s_in - v, h_in].
                        // Exact integral over v in [0, w_in]:
                        let a_tri = 0.5 * l_in * w_in;
                        // Base full prism [0, h_in] minus bottom wedge z_in in [0, s_in - v]:
                        // V_wedge = int_0^{w_in} (l_in - k*v)*(s_in - v) dv = a_tri * (s_in - w_in / 3.)
                        let v_wedge = a_tri * (s_in - w_in / 3.);
                        let v_in = a_tri * h_in - v_wedge;
                        // Moments in (u, v, z_in):
                        // int_0^{w_in} 0.5*(l_in - k*v)^2 * (s_in - v) dv
                        // Using v = w_in * q, l_in - k*v = l_in*(1 - q):
                        // 0.5 * l_in^2 * w_in * int_0^1 (1-q)^2 * (s_in - w_in*q) dq = 0.5 * l_in^2 * w_in * (s_in/3 - w_in/12)
                        let mu_wedge = 0.5 * l_in * l_in * w_in * (s_in / 3. - w_in / 12.);
                        // int_0^{w_in} v*(l_in - k*v)*(s_in - v) dv = l_in*w_in^2 * int_0^1 q*(1-q)*(s_in - w_in*q) dq = l_in*w_in^2 * (s_in/6 - w_in/12)
                        let mv_wedge = l_in * w_in * w_in * (s_in / 6. - w_in / 12.);
                        // int_0^{w_in} (l_in - k*v) * 0.5*(s_in - v)^2 dv
                        // = 0.5 * l_in * w_in * int_0^1 (1-q)*(s_in^2 - 2*s_in*w_in*q + w_in^2*q^2) dq
                        // = 0.5 * l_in * w_in * (s_in^2/2 - s_in*w_in/3 + w_in^2/12)
                        let mz_wedge = 0.5 * l_in * w_in * (s_in * s_in / 2. - s_in * w_in / 3. + w_in * w_in / 12.);
                        let mu_in = a_tri * h_in * (l_in / 3.) - mu_wedge;
                        let mv_in = a_tri * h_in * (w_in / 3.) - mv_wedge;
                        let mz_in = a_tri * h_in * (h_in / 2.) - mz_wedge;
                        // Inner cavity surface area:
                        // top triangle: a_tri
                        // bottom sloped bevel face: a_tri * sqrt(2)
                        // front wall (v=0): l_in * (h_in - s_in)
                        // left wall (u=0): int_0^{w_in} (h_in - (s_in - v)) dv = w_in * (h_in - s_in + w_in / 2.)
                        // hyp wall (u + k*v = l_in): hypot(k, 1) * w_in * (h_in - s_in + w_in / 2.)
                        let a_in = a_tri * (1. + 2f64.sqrt())
                            + l_in * (h_in - s_in)
                            + (1. + hyp_norm) * w_in * (h_in - s_in + w_in / 2.);
                        let inh = Hand {
                            v: v_in,
                            a: a_in,
                            c: [mu_in / v_in + t, mv_in / v_in + t, mz_in / v_in + t],
                        };
                        let v = base_hand.v - inh.v;
                        let a = base_hand.a + inh.a;
                        let c = std::array::from_fn(|i| (base_hand.c[i] * base_hand.v - inh.c[i] * inh.v) / v);
                        let sid = doc.shell(ch, t, None).unwrap();
                        (sid, Hand { v, a, c })
                    }
                    StockKind::Curved { .. } => {
                        let t = 0.5;
                        let inh = curved_inner_section(st, s, t).prism(h - 2. * t, 0.);
                        let v = base_hand.v - inh.v;
                        let a = base_hand.a + inh.a;
                        let c = [
                            (base_hand.c[0] * base_hand.v - inh.c[0] * inh.v) / v,
                            (base_hand.c[1] * base_hand.v - inh.c[1] * inh.v) / v,
                            h / 2.,
                        ];
                        let sid = doc.shell(ch, t, None).unwrap();
                        (sid, Hand { v, a, c })
                    }
                    StockKind::Poly { .. } => {
                        let t = if st.name == "size_2mm" { 0.05 } else if st.name == "size_2000mm" { 20.0 } else { 0.5 };
                        let poly = st.poly_points(s).unwrap();
                        let inner_poly = offset_convex(&poly, t);
                        let inh = Section::from_poly(&inner_poly).prism(h - 2. * t, x_off);
                        let v = base_hand.v - inh.v;
                        let a = base_hand.a + inh.a;
                        let c = [
                            (base_hand.c[0] * base_hand.v - inh.c[0] * inh.v) / v,
                            (base_hand.c[1] * base_hand.v - inh.c[1] * inh.v) / v,
                            h / 2.,
                        ];
                        let sid = doc.shell(ch, t, None).unwrap();
                        (sid, Hand { v, a, c })
                    }
                },
                "CutCorner" => match st.kind {
                    StockKind::Pointed { l, w: pw, h: ph } => {
                        // Cut away z in [-5, 5], removing the entire chamfer and welded vertex!
                        let cutter = doc.add(ShapeKind::Box);
                        doc.set_shape(cutter, Shape::Box { width: l + 10., height: pw + 10., depth: 10. });
                        doc.set_position(cutter, [l / 2., pw / 2., 0.]); // z in [-5, 5]
                        let cid = doc.combine(CombineMode::Cut, &[ch, cutter]).unwrap();
                        // Remaining is original triangle extruded z in [5, ph]
                        let a0 = 0.5 * l * pw;
                        let rem_h = ph - 5.0;
                        let rem = Hand {
                            v: a0 * rem_h,
                            a: 2. * a0 + (l + pw + l.hypot(pw)) * rem_h,
                            c: [l / 3., pw / 3., 5.0 + rem_h / 2.],
                        };
                        (cid, rem)
                    }
                    StockKind::Curved { h: ch_h, l, top_y, .. } => {
                        // Cut away x >= 15.0 (well left of the arc and chamfer at x ~ 22..28)!
                        let cut_x = 15.0;
                        let cutter = doc.add(ShapeKind::Box);
                        doc.set_shape(cutter, Shape::Box { width: 30., height: top_y + 10., depth: ch_h + 10. });
                        doc.set_position(cutter, [cut_x + 15., top_y / 2., ch_h / 2.]);
                        let cid = doc.combine(CombineMode::Cut, &[ch, cutter]).unwrap();
                        // Remaining is exact rectangle [0, cut_x] x [0, top_y] x [0, ch_h]
                        let rem = Section::from_poly(&[[0., 0.], [cut_x, 0.], [cut_x, top_y], [0., top_y]]).prism(ch_h, 0.);
                        let _ = l;
                        (cid, rem)
                    }
                    StockKind::Poly { h: ph, l, top_y, .. } => {
                        let cut_x = if st.name == "size_2mm" { 1.0 } else if st.name == "size_2000mm" { 1000.0 } else { 15.0 };
                        let cw = l * 2.;
                        let cutter = doc.add(ShapeKind::Box);
                        doc.set_shape(cutter, Shape::Box { width: cw, height: top_y * 2., depth: ph + 20. });
                        doc.set_position(cutter, [x_off + cut_x + cw / 2., top_y / 2., ph / 2.]);
                        let cid = doc.combine(CombineMode::Cut, &[ch, cutter]).unwrap();
                        let poly = st.poly_points(s).unwrap();
                        let clipped = clip_halfplane(&poly, 1., 0., cut_x);
                        let rem = Section::from_poly(&clipped).prism(ph, x_off);
                        (cid, rem)
                    }
                },
                "MirrorKeep" => {
                    let off = if st.name == "size_2mm" { -2.0 } else if st.name == "size_2000mm" { -2000.0 } else { -15.0 };
                    let mid = doc.mirror_with_mode(ch, Plane3::Xz, off, true, true).unwrap();
                    let mut hh = base_hand;
                    hh.v *= 2.;
                    hh.a *= 2.;
                    hh.c[1] = off;
                    (mid, hh)
                }
                "MirrorDrop" => {
                    let off = if st.name == "size_2mm" { -2.0 } else if st.name == "size_2000mm" { -2000.0 } else { -15.0 };
                    let mid = doc.mirror_with_mode(ch, Plane3::Xz, off, false, true).unwrap();
                    let mut hh = base_hand;
                    hh.c[1] = 2. * off - hh.c[1];
                    (mid, hh)
                }
                "Linear3" => {
                    let sp = if st.name == "size_2mm" { 3.0 } else if st.name == "size_2000mm" { 3000.0 } else { 25.0 };
                    let pid = doc.pattern(ch, PatternKind::Linear { axis: Axis::Y, spacing: sp, count: 3 }).unwrap();
                    doc.set_whole_body(pid, true);
                    let mut hh = base_hand;
                    hh.v *= 3.;
                    hh.a *= 3.;
                    hh.c[1] += sp;
                    (pid, hh)
                }
                "Circular6" => {
                    let cx = x_off - if st.name == "size_2mm" { 4.0 } else if st.name == "size_2000mm" { 4000.0 } else { 60.0 };
                    let pid = doc.pattern(ch, PatternKind::Circular { axis: Axis::Z, center: [cx, 0., 0.], angle: 360., count: 6 }).unwrap();
                    doc.set_whole_body(pid, true);
                    let mut hh = base_hand;
                    hh.v *= 6.;
                    hh.a *= 6.;
                    hh.c = [cx, 0., hh.c[2]];
                    (pid, hh)
                }
                "PatOfMirror" => {
                    let off = if st.name == "size_2mm" { -2.0 } else if st.name == "size_2000mm" { -2000.0 } else { -15.0 };
                    let sp = if st.name == "size_2mm" { 8.0 } else if st.name == "size_2000mm" { 8000.0 } else { 70.0 };
                    let mid = doc.mirror_with_mode(ch, Plane3::Xz, off, true, true).unwrap();
                    let pid = doc.pattern(mid, PatternKind::Linear { axis: Axis::Y, spacing: sp, count: 3 }).unwrap();
                    doc.set_whole_body(pid, true);
                    let mut hh = base_hand;
                    hh.v *= 6.;
                    hh.a *= 6.;
                    hh.c[1] = off + sp;
                    (pid, hh)
                }
                "Union2" => {
                    let shift = if st.name == "size_2mm" { 3.0 } else if st.name == "size_2000mm" { 3000.0 } else { 25.0 };
                    let other = st.build(&mut doc, s);
                    doc.set_position(other, [0., shift, 0.]);
                    let uid = doc.combine(CombineMode::Union, &[ch, other]).unwrap();
                    let mut hh = base_hand;
                    hh.v *= 2.;
                    hh.a *= 2.;
                    hh.c[1] += shift / 2.;
                    (uid, hh)
                }
                "SecondChamfer" => match st.kind {
                    StockKind::Pointed { l, w: pw, h: ph } => {
                        // Second chamfer on top edge (0,0,ph)-(l,0,ph) of ordinary size 0.5!
                        let b = 0.5;
                        let k = l / pw;
                        let v_cut = l * b * b / 2. - k * b * b * b / 6.;
                        let mx_cut = l * l * b * b / 4. - l * k * b * b * b / 6. + k * k * b.powi(4) / 24.;
                        let my_cut = l * b * b * b / 6. - k * b.powi(4) / 12.;
                        let mz_cut_local = l * b * b * b / 6. - k * b.powi(4) / 24.;
                        let mz_cut = v_cut * ph - mz_cut_local;
                        let tri_xy = l * b - 0.5 * k * b * b;
                        let da = -tri_xy - l * b - 0.5 * b * b - k.hypot(1.) * 0.5 * b * b + 2f64.sqrt() * tri_xy;
                        let v = base_hand.v - v_cut;
                        let a = base_hand.a + da;
                        let c = [
                            (base_hand.c[0] * base_hand.v - mx_cut) / v,
                            (base_hand.c[1] * base_hand.v - my_cut) / v,
                            (base_hand.c[2] * base_hand.v - mz_cut) / v,
                        ];
                        let cid = d_chamfer_pick(&mut doc, ch, b, [l / 2., 0., ph]);
                        (cid, Hand { v, a, c })
                    }
                    _ => {
                        let b = if st.name == "size_2mm" { 0.2 } else if st.name == "size_2000mm" { 50.0 } else { 2.0 };
                        let mut sec = st.section(s).unwrap();
                        sec.add(-0.5 * b * b, [b / 3., b / 3.], b * (2f64.sqrt() - 2.));
                        let cid = d_chamfer_pick(&mut doc, ch, b, [x_off, 0., h / 2.]);
                        (cid, sec.prism(h, x_off))
                    }
                },
                _ => unreachable!(),
            };

            let res_new = build_exact(&doc.tagged_solid_of(id).unwrap());
            writeln!(f, "{}", format_row(&format!("{} {} new", st.name, feat), &res_new, Some(hand))).unwrap();

            let path = place.join(format!("{}-{}.solid.unchecked", st.name, feat));
            doc.save(&path).unwrap();
            let doc2 = Document::open(&path).unwrap();
            let res_open = build_exact(&doc2.tagged_solid_of(id).unwrap());
            writeln!(f, "{}", format_row(&format!("{} {} open", st.name, feat), &res_open, Some(hand))).unwrap();
        }

        // Undo and Redo of Chamfer's Size: outside -> inside -> undo -> redo -> undo
        let s_out = w - 0.001;
        let s_in = w - 1e-5;
        let mut doc = Document::new();
        let ch = st.build(&mut doc, s_out);
        let r0 = build_exact(&doc.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("{} undo_step0_out", st.name), &r0, Some(st.hand(s_out)))).unwrap();
        assert!(doc.set_chamfer(ch, s_in));
        let r1 = build_exact(&doc.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("{} undo_step1_in", st.name), &r1, Some(st.hand(s_in)))).unwrap();
        assert!(doc.undo());
        let r2 = build_exact(&doc.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("{} undo_step2_undo_out", st.name), &r2, Some(st.hand(s_out)))).unwrap();
        assert!(doc.redo());
        let r3 = build_exact(&doc.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("{} undo_step3_redo_in", st.name), &r3, Some(st.hand(s_in)))).unwrap();
        assert!(doc.undo());
        let r4 = build_exact(&doc.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("{} undo_step4_undo_out2", st.name), &r4, Some(st.hand(s_out)))).unwrap();
    }
}

fn d_fillet_pick(d: &mut Document, body: ItemId, r: f64, p: [f64; 3]) -> ItemId {
    let id = d.fillet(body, r, vec![p]).unwrap();
    if p[0].abs() <= 2_000_000. {
        if let Ok(m) = build_exact(&d.tagged_solid_of(body).unwrap()) {
            if let Some(ix) = m.edge_at(p) {
                d.set_pick_names(id, vec![m.edge_name_at(ix as usize, p)]);
            }
        }
    }
    id
}

fn d_chamfer_pick(d: &mut Document, body: ItemId, s: f64, p: [f64; 3]) -> ItemId {
    let id = d.chamfer(body, s, vec![p]).unwrap();
    if p[0].abs() <= 2_000_000. {
        if let Ok(m) = build_exact(&d.tagged_solid_of(body).unwrap()) {
            if let Some(ix) = m.edge_at(p) {
                d.set_pick_names(id, vec![m.edge_name_at(ix as usize, p)]);
            }
        }
    }
    id
}

fn add_rect_sketch(d: &mut Document, plane: Plane, at: [f64; 3], rot: [f64; 3], w: f64, h: f64) -> ItemId {
    let sk = d.add_sketch(plane);
    d.set_position(sk, at);
    d.set_rotation(sk, rot);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [-w / 2., -h / 2.],
            segments: vec![
                Segment::Line { to: [w / 2., -h / 2.] },
                Segment::Line { to: [w / 2., h / 2.] },
                Segment::Line { to: [-w / 2., h / 2.] },
                Segment::Line { to: [-w / 2., -h / 2.] },
            ],
        },
    )
    .unwrap();
    sk
}

fn add_circle_sketch(d: &mut Document, plane: Plane, at: [f64; 3], r: f64) -> ItemId {
    let sk = d.add_sketch(plane);
    d.set_position(sk, at);
    d.sketch_add(sk, Outline::Circle { center: [0., 0.], radius: r }).unwrap();
    sk
}

#[test]
fn item4_ordinary_and_failures() {
    // Part A: 48 ordinary chamfers far from the band
    let mut f = File::create(out_dir().join(format!("{}-item4-ordinary.tsv", tag()))).unwrap();
    writeln!(f, "{HEADER}").unwrap();

    // 1. 10 Boxes
    for (i, &(bw, bh, bd, s, all)) in [
        (20., 20., 20., 1.0, false),
        (20., 20., 20., 2.5, true),
        (50., 12., 8., 1.5, false),
        (100., 40., 30., 5.0, false),
        (10., 10., 10., 0.5, true),
        (4., 4., 4., 0.3, false),
        (200., 60., 15., 3.0, false),
        (30., 30., 30., 4.0, false),
        (15., 25., 35., 2.0, true),
        (80., 80., 10., 2.5, false),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: bw, height: bh, depth: bd });
        let edges = if all { vec![] } else { vec![[bw / 2., bh / 2., 0.]] };
        let ch = d.chamfer(b, s, edges).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("box_{i}"), &res, None)).unwrap();
    }

    // 2. 8 Steps / L-profiles
    for (i, &(l, step_w, h, s)) in [
        (30., 5.0, 20., 1.0),
        (30., 5.0, 20., 2.0),
        (30., 5.0, 20., 4.5),
        (40., 8.0, 50., 3.0),
        (25., 3.0, 15., 1.2),
        (60., 10.0, 30., 4.0),
        (20., 4.0, 10., 0.8),
        (50., 6.0, 40., 2.5),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [l, 0.] },
                    Segment::Line { to: [l, step_w] },
                    Segment::Line { to: [l - 10., step_w] },
                    Segment::Line { to: [l - 10., 15.] },
                    Segment::Line { to: [0., 15.] },
                    Segment::Line { to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = d.extrude(sk, h).unwrap();
        let ch = d.chamfer(ex, s, vec![[l, 0., h / 2.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("step_{i}"), &res, None)).unwrap();
    }

    // 3. 8 Cylinders / Cones rims
    for (i, &(r, top_r, h, s)) in [
        (10.0f64, 10.0f64, 20.0f64, 1.0f64),
        (10., 10., 20., 2.5),
        (25., 25., 10., 2.0),
        (5., 5., 40., 0.8),
        (15., 15., 30., 3.0),
        (12., 8., 20., 1.0),
        (20., 12., 30., 1.5),
        (8., 8., 8., 1.2),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let id = if (r - top_r).abs() < 1e-12 {
            let c = d.add(ShapeKind::Cylinder);
            d.set_shape(c, Shape::Cylinder { radius: r, height: h });
            c
        } else {
            let c = d.add(ShapeKind::Cone);
            d.set_shape(c, Shape::Cone { radius: r, top_radius: top_r, height: h });
            c
        };
        let ch = d.chamfer(id, s, vec![[top_r, h / 2., 0.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("cyl_{i}"), &res, None)).unwrap();
    }

    // 4. 8 Loft faces
    let loft_specs: &[(&str, f64, f64, [f64; 3], f64, bool)] = &[
        ("rect_taper_1", 20., 12., [0., 0., 0.], 1.0, false),
        ("rect_taper_2", 20., 12., [0., 0., 0.], 2.0, false),
        ("rect_shift_1", 20., 14., [0., 0., 0.], 1.0, false),
        ("rect_rot15", 20., 16., [0., 0., 15.], 0.8, false),
        ("rect_rot30", 20., 16., [0., 0., 30.], 0.5, false),
        ("circ_to_circ", 12., 8., [0., 0., 0.], 1.0, true),
        ("circ_to_circ_2", 18., 10., [0., 0., 0.], 1.5, true),
        ("rect_big", 40., 24., [0., 0., 0.], 2.5, false),
    ];
    for (i, &(name, w1, w2, rot, s, circ)) in loft_specs.iter().enumerate() {
        let mut d = Document::new();
        let (a, b) = if circ {
            (
                add_circle_sketch(&mut d, Plane::Xy, [0., 0., 0.], w1),
                add_circle_sketch(&mut d, Plane::Xy, [0., 0., 30.], w2),
            )
        } else {
            let dx = if name.contains("shift") { 3. } else { 0. };
            (
                add_rect_sketch(&mut d, Plane::Xy, [0., 0., 0.], [0.; 3], w1, w1),
                add_rect_sketch(&mut d, Plane::Xy, [dx, 0., 30.], rot, w2, w2),
            )
        };
        let l = d.loft(&[a, b]).unwrap();
        let pick = if circ { [w1, 0., 0.] } else { [w1 / 2., 0., 0.] };
        let ch = d.chamfer(l, s, vec![pick]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("loft_{i}_{name}"), &res, None)).unwrap();
    }

    // 5. 6 Chamfers after a Shell
    for (i, &(bw, bh, bd, t, s, open)) in [
        (30., 30., 30., 2.0, 0.8, false),
        (30., 30., 30., 3.0, 1.0, true),
        (40., 20., 25., 2.5, 0.6, true),
        (50., 40., 20., 4.0, 1.2, false),
        (24., 24., 24., 2.0, 0.5, true),
        (36., 28., 18., 3.0, 0.9, false),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: bw, height: bh, depth: bd });
        let face = open.then_some(FacePick { point: [0., bh / 2., 0.], normal: [0., 1., 0.] });
        let sh = d.shell(b, t, face).unwrap();
        let ch = d.chamfer(sh, s, vec![[bw / 2., -bh / 2., 0.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("after_shell_{i}"), &res, None)).unwrap();
    }

    // 6. 6 Chamfers after a Pattern
    for (i, &(circular, count, s)) in [
        (false, 2u32, 1.0),
        (false, 3, 1.5),
        (false, 4, 0.8),
        (true, 3, 1.0),
        (true, 4, 1.2),
        (true, 6, 0.7),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 10., height: 10., depth: 10. });
        let pat = if circular {
            PatternKind::Circular { axis: Axis::Z, center: [-20., 0., 0.], angle: 360., count }
        } else {
            PatternKind::Linear { axis: Axis::X, spacing: 20., count }
        };
        let p = d.pattern(b, pat).unwrap();
        d.set_whole_body(p, true);
        let ch = d.chamfer(p, s, vec![[5., 5., 0.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(f, "{}", format_row(&format!("after_pat_{i}"), &res, None)).unwrap();
    }

    // Part B: Measurement's own failure probes
    let mut ff = File::create(out_dir().join(format!("{}-item4-failures.tsv", tag()))).unwrap();
    writeln!(ff, "{HEADER}").unwrap();

    // B1: Loft with spline edges (circle-to-rect and rotated-rect), chamfered near/at/over width
    for &(name, kind, sizes) in &[
        ("loft_circ_rect", 0, &[0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 20.0][..]),
        ("loft_rot45_rect", 1, &[0.5, 1.0, 1.99999, 2.0, 2.00001, 5.0, 10.0][..]),
        ("loft_thin_rot20", 2, &[1.99995, 1.99999, 2.0, 2.00001, 2.00005, 2.5][..]),
    ] {
        for &s in sizes {
            let mut d = Document::new();
            let (l, pick) = match kind {
                0 => {
                    let a = add_circle_sketch(&mut d, Plane::Xy, [0., 0., 0.], 10.);
                    let b = add_rect_sketch(&mut d, Plane::Xy, [0., 0., 20.], [0.; 3], 16., 16.);
                    (d.loft(&[a, b]).unwrap(), [8., 0., 20.])
                }
                1 => {
                    let a = add_rect_sketch(&mut d, Plane::Xy, [0., 0., 0.], [0.; 3], 16., 16.);
                    let b = add_rect_sketch(&mut d, Plane::Xy, [0., 0., 20.], [0., 0., 45.], 16., 16.);
                    (d.loft(&[a, b]).unwrap(), [8., 0., 0.])
                }
                _ => {
                    let a = add_rect_sketch(&mut d, Plane::Xy, [0., 0., 0.], [0.; 3], 20., 20.);
                    let b = add_rect_sketch(&mut d, Plane::Xy, [0., 0., 2.0], [0., 0., 20.], 20., 20.);
                    (d.loft(&[a, b]).unwrap(), [10., 0., 0.])
                }
            };
            let ch = d.chamfer(l, s, vec![pick]).unwrap();
            let res = build_exact(&d.tagged_solid_of(ch).unwrap());
            writeln!(ff, "{}", format_row(&format!("{name} s={s}"), &res, None)).unwrap();
        }
    }

    // B2: Single closed edge face (Cylinder rim near/at/over height and radius)
    for &(r, h, s) in &[
        (10., 2.0, 1.0),
        (10., 2.0, 1.99995),
        (10., 2.0, 1.99999),
        (10., 2.0, 2.0),
        (10., 2.0, 2.00001),
        (10., 2.0, 2.00005),
        (10., 2.0, 2.5),
        (2.0, 20.0, 1.99995),
        (2.0, 20.0, 1.99999),
        (2.0, 20.0, 2.0),
        (2.0, 20.0, 2.00001),
        (2.0, 20.0, 2.5),
    ] {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: r, height: h });
        let ch = d.chamfer(c, s, vec![[r, h / 2., 0.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(ff, "{}", format_row(&format!("cyl_r{r}_h{h}_s{s}"), &res, None)).unwrap();
    }

    // B3: Cone frustum (closed cap edge) near/at/over slant height
    for &s in &[1.0, 1.99999, 2.0, 2.00001, 2.5] {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cone);
        d.set_shape(c, Shape::Cone { radius: 10., top_radius: 8., height: 2.0 });
        let ch = d.chamfer(c, s, vec![[8., 1., 0.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(ff, "{}", format_row(&format!("cone_h2_s{s}"), &res, None)).unwrap();
    }

    // B4: Face with no other edge beside picked one: D-shape (1 line + 1 arc) and Triangle
    for &s in &[1.0, 1.99995, 1.99999, 2.0, 2.00001, 2.00005, 2.5] {
        // D-shape: line from (-10, 0) to (10, 0), arc through (0, 2) back to (-10, 0)
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.sketch_add(
            sk,
            Outline::Path {
                start: [-10., 0.],
                segments: vec![
                    Segment::Line { to: [10., 0.] },
                    Segment::Arc { through: [0., 2.], to: [-10., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = d.extrude(sk, 20.).unwrap();
        let ch = d.chamfer(ex, s, vec![[0., 0., 0.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(ff, "{}", format_row(&format!("dshape_s{s}"), &res, None)).unwrap();
    }

    // Triangle over width
    let tri = MyStock { name: "tri", kind: StockKind::Pointed { l: 24., w: 2.0, h: 35. } };
    for &s in &[2.00001, 2.00003, 2.00005, 2.0001, 2.5] {
        let mut d = Document::new();
        let ch = tri.build(&mut d, s);
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(ff, "{}", format_row(&format!("tri_over_s{s}"), &res, None)).unwrap();
    }

    // B5: Cylinder with bore (ring cap) near/at/over wall thickness (r_out=10, r_in=8 => wall=2)
    for &s in &[1.0, 1.99995, 1.99999, 2.0, 2.00001, 2.00005, 2.5] {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: 10., height: 20. });
        let h = d.hole(c, 16., None, FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
        let ch = d.chamfer(h, s, vec![[10., 10., 0.]]).unwrap();
        let res = build_exact(&d.tagged_solid_of(ch).unwrap());
        writeln!(ff, "{}", format_row(&format!("ring_wall2_s{s}"), &res, None)).unwrap();
    }
}

#[test]
fn item4_tracked_30() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases: &[(&str, u64)] = &[
        ("app/src/edge_edit/clamp.solid", 12),
        ("crates/model/tests/seed_off/enclosure-utn.solid", 17),
        ("crates/model/tests/seed_off/review_ab/F70n-seedsup.solid", 17),
        ("crates/model/tests/seed_off/review_ab/LM-on.solid", 17),
        ("crates/model/tests/seed_off/review_ab/MM-seedsup.solid", 17),
        ("crates/model/tests/seed_off/review_ab/allsup.solid", 17),
        ("docs/notes/2026-12-02/by-hand-4/pillow-h60-approx.solid", 15),
        ("docs/notes/2026-12-02/by-hand-5/cap.solid", 16),
        ("docs/notes/2026-12-03/by-hand-6/clevis-changed.solid", 14),
        ("docs/notes/2026-12-03/by-hand-6/hub-v1.solid", 12),
        ("docs/notes/2026-12-03/by-hand-7/shaft.solid", 12),
        ("docs/notes/2026-12-03/by-hand-8/parts/plate-built.solid", 14),
        ("docs/notes/2026-12-04/by-hand-9/parts/block-built.solid", 14),
        ("docs/notes/2026-12-04/by-hand-9/parts/clamp.solid", 12),
        ("docs/notes/2026-12-05/review-t-work/cap-active-trimmed.solid", 16),
        ("docs/notes/2026-12-06/by-hand-10/parts/clamp.solid", 12),
        ("docs/notes/2026-12-06/by-hand-10/parts/plate-changed.solid", 16),
        ("docs/notes/2026-12-06/by-hand-11/parts/hinge-a.solid", 12),
        ("docs/notes/2026-12-06/by-hand-11/parts/shaft-built.solid", 12),
        ("docs/notes/2026-12-06/by-hand-12/parts/o-enc.solid", 31),
        ("docs/notes/2026-12-06/review-ab-work/parts-v2/CM-seedsup.solid", 17),
        ("docs/notes/2026-12-06/review-ab-work/parts-v2/LL-m1sup.solid", 17),
        ("docs/notes/2026-12-06/review-ab-work/parts-v2/ML-on.solid", 17),
        ("docs/notes/2026-12-06/review-ab-work/parts-v2/RPxy-on.solid", 17),
        ("docs/notes/2026-12-07/review-ag-2-parts/b1-bracket-circle-60.solid", 13),
        ("tools/gate/parts/enclosure.solid", 17),
        ("app/src/export/seedfail.solid", 17),
        ("crates/model/tests/seed_off/review_ab/M-on.solid", 17),
        ("docs/notes/2026-12-06/by-hand-10/parts/plate1.solid", 14),
        ("docs/notes/2026-12-06/review-ab-work/parts-v2/M-m1sup.solid", 17),
    ];
    let mut f = File::create(out_dir().join(format!("{}-item4-tracked.tsv", tag()))).unwrap();
    writeln!(f, "{HEADER}").unwrap();
    for &(rel, id_raw) in cases {
        let doc = Document::open(&root.join(rel)).unwrap();
        let id: ItemId = id_raw;
        let res = build_exact(&doc.tagged_solid_of(id).unwrap());
        writeln!(f, "{}", format_row(&format!("{rel} #{id_raw}"), &res, None)).unwrap();
    }
}

#[test]
fn item5_unseen_welds() {
    let mut f = File::create(out_dir().join(format!("{}-item5.tsv", tag()))).unwrap();
    writeln!(f, "{HEADER}").unwrap();

    // Attack 1: Oblique corner amplification!
    // Narrow vertical face x=30, y in [0, 2], then next edge goes at shallow angle `alpha` to the vertical (nearly tangent!)
    // so moving the rail by `gap` moves the corner along the next edge by `gap / sin(alpha)` > 5e-5!
    // Wait: make BOTH a straight-extrusion version (face consumed) AND a tapered version (face survives at one end)!
    for &alpha_deg in &[5.0f64, 10.0, 15.0, 20.0, 30.0] {
        let alpha = alpha_deg.to_radians();
        // Next edge goes from (30, 2) in direction (-sin(alpha), cos(alpha)) to y=14:
        let dy = 12.0;
        let top_x = 30. - dy * alpha.tan();
        let st = MyStock {
            name: "oblique",
            kind: StockKind::Poly { angle: 90., h: 80., l: 30., w: 2.0, top_x, top_y: 14., x_off: 0. },
        };
        for &d in &[-4.5e-5, -4e-5, -3e-5, -2e-5, -1e-5, 1e-5, 3e-5, 4.5e-5] {
            let s = 2.0 + d;
            let mut doc = Document::new();
            let ch = st.build(&mut doc, s);
            let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
            let hand = st.hand(s);
            writeln!(f, "{}", format_row(&format!("oblique_a{alpha_deg}_d{d:+.6}"), &res, Some(hand))).unwrap();
        }
    }

    // Attack 2: Curved tangent neighbour!
    // Vertical edge (30, 0) -> (30, 2), then TANGENT circular arc of radius R = 20 centered at (10, 2) from 0° to 90°!
    // Moving the rail by 4e-5 moves the intersection along the circle by sqrt(2*20*4e-5) = 0.04 mm (800x > 5e-5)!
    for &r in &[6.0f64, 20.0] {
        let st = MyStock {
            name: "tangent_arc",
            kind: StockKind::Curved { h: 80., l: 30., w: 2.0, r, start_deg: 0.0, top_y: 2.0 + r + 4.0 },
        };
        for &d in &[-4.5e-5, -3e-5, -1e-5, 1e-5, 3e-5, 4.5e-5] {
            let s = 2.0 + d;
            let mut doc = Document::new();
            let ch = st.build(&mut doc, s);
            let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
            let hand = st.hand(s);
            writeln!(f, "{}", format_row(&format!("tangent_arc_r{r}_d{d:+.6}"), &res, Some(hand))).unwrap();
        }
    }

    // Attack 3: Rail welded along its length with BOTH ENDS FIXED!
    // Variant 3A: Extrude on XY where bottom edge is [0,0]->[30,0], top of bottom strip dips down in the middle
    // as a concave circular arc from (0, 6) through (15, 2.0) to (30, 6)!
    // Pick the horizontal edge (0,0,0)-(30,0,0) on z=0. Face z=0 has width 6 at both ends x=0,30 and width 2.0 at x=15!
    // Both ends of the rail are fixed (far from weld), and face z=0 SURVIVES!
    for &d in &[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5] {
        let s = 2.0 + d;
        // Build block 30 x 10 x 20, cut a cylinder along Z centered at (15, 2 + R, 0) of radius R = 30.125?
        // Circle through (0, 6), (15, 2), (30, 6): center (15, 2 + R), (15)^2 + (R - 4)^2 = R^2 => 225 + 16 = 8R => R = 241/8 = 30.125!
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        doc.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 6.] },
                    Segment::Arc { through: [15., 2.0], to: [0., 6.] },
                    Segment::Line { to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = doc.extrude(sk, 20.).unwrap();
        let m = build_exact(&doc.tagged_solid_of(ex).unwrap()).unwrap();
        let p = [15., 0., 0.];
        let ix = m.edge_at(p).unwrap();
        let ch = doc.chamfer(ex, s, vec![p]).unwrap();
        doc.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
        let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
        // Exact hand volume for s <= 2.0:
        // Stock base area: rect 30*6 - circular segment of radius R=30.125, chord 30 (sagitta 4).
        let r: f64 = 241.0 / 8.0;
        let half_ang: f64 = (15.0 / r).asin();
        let seg_area = r * r * (half_ang - half_ang.sin() * half_ang.cos());
        let base_area = 30. * 6. - seg_area;
        let stock_v = base_area * 20.;
        // Chamfer on edge (0,0,0)-(30,0,0) of size s <= 2.0 removes an EXACT triangular prism 0.5 * s^2 * 30!
        // Because at every x in [0, 30], y_top(x) >= 2.0 >= s, so the bevel does NOT reach the arc!
        let sc = s.min(2.0);
        let hand_v = stock_v - 0.5 * sc * sc * 30.0;
        // Exact hand area:
        let arc_len = r * 2. * half_ang;
        let stock_a = 2. * base_area + (30. + 6. + 6. + arc_len) * 20.;
        let hand_a = stock_a - 2. * 30. * sc - sc * sc + 30. * sc * 2f64.sqrt();
        let y_seg_c = (2.0 + r) - 4. * r * half_ang.sin().powi(3) / (3. * (2. * half_ang - (2. * half_ang).sin()));
        let my_base = 30. * 6. * 3. - seg_area * y_seg_c;
        let v_cut = 0.5 * sc * sc * 30.0;
        let cy = (my_base * 20. - v_cut * (sc / 3.)) / hand_v;
        let cz = (stock_v * 10. - v_cut * (sc / 3.)) / hand_v;
        let hand = Hand { v: hand_v, a: hand_a, c: [15., cy, cz] };
        writeln!(f, "{}", format_row(&format!("mid_arc_dip_d{d:+.6}"), &res, Some(hand))).unwrap();
    }

    // Variant 3B: V-notch dipping to y = 2.0 at x = 15 (a sharp corner vertex IS at (15, 2, 0), and ends at x=0,30 are y=6, face z=0 SURVIVES!)
    for &d in &[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5] {
        let s = 2.0 + d;
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        doc.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 6.] },
                    Segment::Line { to: [15., 2.0] },
                    Segment::Line { to: [0., 6.] },
                    Segment::Line { to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = doc.extrude(sk, 20.).unwrap();
        let m = build_exact(&doc.tagged_solid_of(ex).unwrap()).unwrap();
        let p = [15., 0., 0.];
        let ix = m.edge_at(p).unwrap();
        let ch = doc.chamfer(ex, s, vec![p]).unwrap();
        doc.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
        let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
        let base_area = 30. * 6. - 0.5 * 30. * 4.;
        let stock_v = base_area * 20.;
        let sc = s.min(2.0);
        let v_cut = 0.5 * sc * sc * 30.0;
        let hand_v = stock_v - v_cut;
        let stock_a = 2. * base_area + (30. + 6. + 6. + 2. * 15f64.hypot(4.)) * 20.;
        let hand_a = stock_a - 2. * 30. * sc - sc * sc + 30. * sc * 2f64.sqrt();
        let my_base = 30. * 6. * 3. - (0.5 * 30. * 4.) * (6. - 4. / 3.);
        let cy = (my_base * 20. - v_cut * (sc / 3.)) / hand_v;
        let cz = (stock_v * 10. - v_cut * (sc / 3.)) / hand_v;
        let hand = Hand { v: hand_v, a: hand_a, c: [15., cy, cz] };
        writeln!(f, "{}", format_row(&format!("mid_vnotch_d{d:+.6}"), &res, Some(hand))).unwrap();
    }

    // Variant 3C: Tapered trapezoid face (width 2.0 at x=0, width 5.0 at x=30): face SURVIVES, corner at (0, 2, 0) welds!
    // Plus oblique angle at x=0!
    for &d in &[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5] {
        let s = 2.0 + d;
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        doc.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 5.0] },
                    Segment::Line { to: [0., 2.0] },
                    Segment::Line { to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = doc.extrude(sk, 20.).unwrap();
        let m = build_exact(&doc.tagged_solid_of(ex).unwrap()).unwrap();
        let p = [15., 0., 0.];
        let ix = m.edge_at(p).unwrap();
        let ch = doc.chamfer(ex, s, vec![p]).unwrap();
        doc.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
        let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
        let sec0 = Section::from_poly(&[[0., 0.], [30., 0.], [30., 5.], [0., 2.]]);
        let stock_h = sec0.prism(20., 0.);
        let sc = s.min(2.0);
        let v_cut = 0.5 * sc * sc * 30.0;
        let hand_v = stock_h.v - v_cut;
        let hand_a = stock_h.a - 2. * 30. * sc - sc * sc + 30. * sc * 2f64.sqrt();
        let hand_c = [
            (stock_h.c[0] * stock_h.v - v_cut * 15.) / hand_v,
            (stock_h.c[1] * stock_h.v - v_cut * (sc / 3.)) / hand_v,
            (stock_h.c[2] * stock_h.v - v_cut * (sc / 3.)) / hand_v,
        ];
        writeln!(f, "{}", format_row(&format!("taper_2to5_d{d:+.6}"), &res, Some(Hand { v: hand_v, a: hand_a, c: hand_c }))).unwrap();
    }

    // Attack 4: Chamfer of TWO edges that meet, each near its width!
    // 4A: Thin plate 20 x 20 x 2.0: pick two adjacent bottom edges (0, -1, 10) and (10, -1, 0) meeting at (10, -1, 10)
    for &d in &[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5] {
        let s = 2.0 + d;
        let mut d_doc = Document::new();
        let b = d_doc.add(ShapeKind::Box);
        d_doc.set_shape(b, Shape::Box { width: 20., height: 2.0, depth: 20. });
        // Box is [-10,10] x [-1,1] x [-10,10]. Bottom face y=-1. Pick edges (x=10, y=-1) and (z=10, y=-1).
        let ch = d_doc.chamfer(b, s, vec![[10., -1., 0.], [0., -1., 10.]]).unwrap();
        let res = build_exact(&d_doc.tagged_solid_of(ch).unwrap());
        // Exact hand for box W x H x D with two meeting bottom edges chamfered by s <= H:
        // Two bevel planes x + (y+1) = 10 - s? No, y=-1..1, x=-10..10, z=-10..10.
        // Local coords u = 10 - x in [0, 20], v = 10 - z in [0, 20], t = y + 1 in [0, 2].
        // Chamfer removes {u + t <= s} U {v + t <= s} = {min(u, v) <= s - t} for t in [0, s].
        // Slice at height t in [0, s]: removed L-strip of width w_t = s - t from [0,20]x[0,20]:
        // area(t) = 20*w_t + 20*w_t - w_t^2 = 40*(s-t) - (s-t)^2.
        // V_cut = int_0^s (40*r - r^2) dr = 20*s^2 - s^3/3!
        let sc = s.min(2.0);
        let v_cut = 20. * sc * sc - sc * sc * sc / 3.;
        let hand_v = 20. * 2. * 20. - v_cut;
        // Area:
        // Bottom loses 40*s - s^2. Two side walls lose 20*s each = 40*s. Two opposite side walls lose 0.5*s^2 each = s^2.
        // Two bevels: each is trapezoid of base 20, top 20-s, slant height s*sqrt(2) => 2 * (20 - s/2) * s * sqrt(2) = (40*s - s^2)*sqrt(2).
        let stock_a = 2. * (20. * 20. + 20. * 2. + 20. * 2.);
        let hand_a = stock_a - (40. * sc - sc * sc) - 40. * sc - sc * sc + (40. * sc - sc * sc) * 2f64.sqrt();
        // Moments in (u, v, t):
        // At r = s - t: removed region is [0,r]x[0,20] U [0,20]x[0,r].
        // int u dA = (r^2/2)*20 + (20 - r)*r*(r + (20-r)/2) = 10*r^2 + r*(20-r)*(10 + r/2) = 10*r^2 + r*(200 - r^2/2) = 200*r + 10*r^2 - r^3/2!
        // int_0^s (200*r + 10*r^2 - r^3/2) dr = 100*s^2 + 10/3*s^3 - s^4/8.
        let mu_cut = 100. * sc * sc + (10. / 3.) * sc.powi(3) - sc.powi(4) / 8.;
        // int t dV = int_0^s (s - r)*(40*r - r^2) dr = 40*s^3/6 - s^4/12 = 20/3*s^3 - s^4/12.
        let mt_cut = (20. / 3.) * sc.powi(3) - sc.powi(4) / 12.;
        let cu = (800. * 10. - mu_cut) / hand_v;
        let ct = (800. * 1. - mt_cut) / hand_v;
        let hand = Hand { v: hand_v, a: hand_a, c: [10. - cu, ct - 1., 10. - cu] };
        writeln!(f, "{}", format_row(&format!("two_meeting_plate_d{d:+.6}"), &res, Some(hand))).unwrap();
    }

    // 4B: Square bar 2.0 x 2.0 x 40: pick TWO parallel or TWO meeting edges near width 2.0!
    for &d in &[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5] {
        let s = 2.0 + d;
        let mut d_doc = Document::new();
        let b = d_doc.add(ShapeKind::Box);
        d_doc.set_shape(b, Shape::Box { width: 2.0, height: 2.0, depth: 40.0 });
        // Pick two meeting edges at corner (1, -1, 20): edge (1, -1, z) and edge (x, -1, 20)
        let ch = d_doc.chamfer(b, s, vec![[1., -1., 0.], [0., -1., 20.]]).unwrap();
        let res = build_exact(&d_doc.tagged_solid_of(ch).unwrap());
        // Local u = 1 - x in [0, 2], v = 20 - z in [0, 40], t = y + 1 in [0, 2].
        // Slice at r = s - t in [0, s]: removed L-strip of width r from [0, 2] x [0, 40]:
        // area(r) = 40*r + 2*r - r^2 = 42*r - r^2.
        let sc = s.min(2.0);
        let v_cut = 21. * sc * sc - sc.powi(3) / 3.;
        let hand_v = 160. - v_cut;
        let stock_a = 2. * (2. * 2. + 2. * 40. + 2. * 40.);
        let hand_a = stock_a - (42. * sc - sc * sc) - 42. * sc - sc * sc + (42. * sc - sc * sc) * 2f64.sqrt();
        // mu: int_0^s (2*r^2/2? Wait: [0,r]x[0,40] has u-moment 40*r^2/2 = 20*r^2; [r,2]x[0,r] has u-moment r*(4 - r^2)/2)
        // Total mu(r) = 20*r^2 + 2*r - r^3/2 => int = 20/3*s^3 + s^2 - s^4/8.
        let mu_cut = (20. / 3.) * sc.powi(3) + sc * sc - sc.powi(4) / 8.;
        // mv: [0,2]x[0,r] has v-moment 2*r^2/2 = r^2; [0,r]x[r,40] has v-moment r*(1600 - r^2)/2 = 800*r - r^3/2.
        // Total mv(r) = 800*r + r^2 - r^3/2 => int = 400*s^2 + s^3/3 - s^4/8.
        let mv_cut = 400. * sc * sc + sc.powi(3) / 3. - sc.powi(4) / 8.;
        let mt_cut = 7. * sc.powi(3) - sc.powi(4) / 12.;
        let hand = Hand {
            v: hand_v,
            a: hand_a,
            c: [1. - (160. * 1. - mu_cut) / hand_v, (160. * 1. - mt_cut) / hand_v - 1., 20. - (160. * 20. - mv_cut) / hand_v],
        };
        writeln!(f, "{}", format_row(&format!("two_meeting_bar_d{d:+.6}"), &res, Some(hand))).unwrap();
    }

    // Attack 5: Tolerance growth from Boolean / curved intersection, then chamfer near width!
    for &d in &[-4.5e-5, -1e-5, 1e-5, 4.5e-5] {
        let s = 2.0 + d;
        let mut doc = Document::new();
        let b = doc.add(ShapeKind::Box);
        doc.set_shape(b, Shape::Box { width: 30., height: 40., depth: 10. });
        doc.set_position(b, [0., 0., 0.]);
        let cyl = doc.add(ShapeKind::Cylinder);
        doc.set_shape(cyl, Shape::Cylinder { radius: 8.0, height: 60. });
        doc.set_position(cyl, [15.0, 0., 5.0]);
        let cut = doc.combine(CombineMode::Cut, &[b, cyl]).unwrap();
        let ch = doc.chamfer(cut, s, vec![[15.0, 0., -5.0]]).unwrap();
        let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
        let sc = s.min(2.0);
        let q_area = 0.25 * PI * 64.;
        let base_a = 30. * 10. - q_area - 0.5 * sc * sc;
        let hand_v = base_a * 40.;
        let perim = 30. + 10. + (30. - 8.) + (10. - 8.) + 0.5 * PI * 8. - 2. * sc + sc * 2f64.sqrt();
        let hand_a = 2. * base_a + perim * 40.;
        let qc_off = 4. * 8. / (3. * PI);
        let mx = -q_area * (15. - qc_off) - 0.5 * sc * sc * (15. - sc / 3.);
        let mz = -q_area * (5. - qc_off) - 0.5 * sc * sc * (-5. + sc / 3.);
        let hand = Hand { v: hand_v, a: hand_a, c: [mx / base_a, 0., mz / base_a] };
        writeln!(f, "{}", format_row(&format!("bool_cyl_strip_d{d:+.6}"), &res, Some(hand))).unwrap();
    }

    // Attack 7: More mid-rail fixed-end welds (hole tangent to rail, rect notch in middle, slanted oblique end > 5e-5)!
    // 7A: Plate 30x10x20 with through-hole of diameter 4 centered at (15, 4, 10) -> distance from edge (y=0,z=0) to hole is 2.0!
    for &d in &[-4.5e-5, -1e-5, 0.0, 1e-5, 4.5e-5] {
        let s = 2.0 + d;
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        doc.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 10.] },
                    Segment::Line { to: [0., 10.] },
                    Segment::Line { to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = doc.extrude(sk, 20.).unwrap();
        let ho = doc.hole(ex, 4.0, None, FacePick { point: [15., 4., 20.], normal: [0., 0., 1.] }).unwrap();
        let ch = doc.chamfer(ho, s, vec![[15., 0., 0.]]).unwrap();
        let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
        let sc = s.min(2.0);
        let base_a = 300. - 4. * PI;
        let v_cut = 0.5 * sc * sc * 30.;
        let hand_v = base_a * 20. - v_cut;
        let stock_a = 2. * base_a + (80. + 4. * PI) * 20.;
        let hand_a = stock_a - 2. * 30. * sc - sc * sc + 30. * sc * 2f64.sqrt();
        let my_base = 300. * 5. - (4. * PI) * 4.;
        let cy = (my_base * 20. - v_cut * (sc / 3.)) / hand_v;
        let cz = (base_a * 20. * 10. - v_cut * (sc / 3.)) / hand_v;
        writeln!(f, "{}", format_row(&format!("mid_hole_d{d:+.6}"), &res, Some(Hand { v: hand_v, a: hand_a, c: [15., cy, cz] }))).unwrap();
    }

    // 7B: Rectangular notch in middle: [12..18] dips to y = 2.0 while ends x=0..12 and 18..30 are at y=6!
    for &d in &[-4.5e-5, -1e-5, 0.0, 1e-5, 4.5e-5] {
        let s = 2.0 + d;
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        doc.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 6.] },
                    Segment::Line { to: [18., 6.] },
                    Segment::Line { to: [18., 2.0] },
                    Segment::Line { to: [12., 2.0] },
                    Segment::Line { to: [12., 6.] },
                    Segment::Line { to: [0., 6.] },
                    Segment::Line { to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = doc.extrude(sk, 20.).unwrap();
        let ch = doc.chamfer(ex, s, vec![[15., 0., 0.]]).unwrap();
        let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
        let sec = Section::from_poly(&[[0., 0.], [30., 0.], [30., 6.], [18., 6.], [18., 2.], [12., 2.], [12., 6.], [0., 6.]]);
        let st_h = sec.prism(20., 0.);
        let sc = s.min(2.0);
        let v_cut = 0.5 * sc * sc * 30.;
        let hand_v = st_h.v - v_cut;
        let hand_a = st_h.a - 2. * 30. * sc - sc * sc + 30. * sc * 2f64.sqrt();
        let cy = (st_h.c[1] * st_h.v - v_cut * (sc / 3.)) / hand_v;
        let cz = (st_h.c[2] * st_h.v - v_cut * (sc / 3.)) / hand_v;
        writeln!(f, "{}", format_row(&format!("mid_rect_notch_d{d:+.6}"), &res, Some(Hand { v: hand_v, a: hand_a, c: [15., cy, cz] }))).unwrap();
    }

    // 7C: Slanted left edge at 15° to y=0: (0,0)->(30,0)->(30,6)->(2/tan(15°), 2)->(0,0)!
    // Face z=0 survives! Corner at (2/tan(15°), 2, 0) moves along 15° line by gap / sin(15°) (~3.86*gap > 5e-5 at gap=4e-5)!
    for &d in &[-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5] {
        let s = 2.0 + d;
        let x1 = 2.0 / 15.0f64.to_radians().tan();
        let mut doc = Document::new();
        let sk = doc.add_sketch(Plane::Xy);
        doc.sketch_add(
            sk,
            Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 6.] },
                    Segment::Line { to: [x1, 2.0] },
                    Segment::Line { to: [0., 0.] },
                ],
            },
        )
        .unwrap();
        let ex = doc.extrude(sk, 20.).unwrap();
        let ch = doc.chamfer(ex, s, vec![[15., 0., 0.]]).unwrap();
        let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
        // Exact hand for chamfer on (0,0,0)-(30,0,0) of size sc <= 2:
        // Left boundary is x = cot(15°)*y = c15*y. So at y in [0, sc], x runs from c15*y to 30!
        let c15 = 1.0 / 15.0f64.to_radians().tan();
        let sc = s.min(2.0);
        let sec = Section::from_poly(&[[0., 0.], [30., 0.], [30., 6.], [x1, 2.]]);
        let st_h = sec.prism(20., 0.);
        // V_cut = int_0^sc (30 - c15*y)*(sc - y) dy = 15*sc^2 - c15*sc^3/6
        let v_cut = 15. * sc * sc - c15 * sc.powi(3) / 6.;
        let hand_v = st_h.v - v_cut;
        // Areas:
        // z=0 loses int_0^sc (30 - c15*y) dy = 30*sc - 0.5*c15*sc^2
        // y=0 loses 30*sc
        // x=30 loses 0.5*sc^2
        // slanted wall x = c15*y loses hypot(c15, 1) * 0.5*sc^2
        // bevel gains sqrt(2) * (30*sc - 0.5*c15*sc^2)
        let tri_xy = 30. * sc - 0.5 * c15 * sc * sc;
        let hand_a = st_h.a - tri_xy - 30. * sc - 0.5 * sc * sc - c15.hypot(1.) * 0.5 * sc * sc + 2f64.sqrt() * tri_xy;
        // Moments of cut:
        // int x dV = int_0^sc 0.5*(900 - c15^2*y^2)*(sc - y) dy = 0.5*(450*sc^2 - c15^2*sc^4/12)
        let mx_cut = 225. * sc * sc - c15 * c15 * sc.powi(4) / 24.;
        // int y dV = int_0^sc y*(30 - c15*y)*(sc - y) dy = 5*sc^3 - c15*sc^4/12
        let my_cut = 5. * sc.powi(3) - c15 * sc.powi(4) / 12.;
        // int z dV = int_0^sc (30 - c15*y)*0.5*(sc - y)^2 dy = 5*sc^3 - c15*sc^4/24
        let mz_cut = 5. * sc.powi(3) - c15 * sc.powi(4) / 24.;
        let hand = Hand {
            v: hand_v,
            a: hand_a,
            c: [
                (st_h.c[0] * st_h.v - mx_cut) / hand_v,
                (st_h.c[1] * st_h.v - my_cut) / hand_v,
                (st_h.c[2] * st_h.v - mz_cut) / hand_v,
            ],
        };
        writeln!(f, "{}", format_row(&format!("slanted15_d{d:+.6}"), &res, Some(hand))).unwrap();
    }

    // Attack 6: Very large part (10,000 mm) and very far part (100 km) at 4.5e-5
    for &(label, h, l, w, top_x, top_y, x_off) in &[
        ("huge_10000", 10000., 10000., 50., 8000., 5000., 0.),
        ("far_100km_a150", 45., 28., 2.0, 22., 14., 100_000_000.),
    ] {
        let angle = if label.contains("a150") { 150. } else { 90. };
        let st = MyStock { name: label, kind: StockKind::Poly { angle, h, l, w, top_x, top_y, x_off } };
        for &d in &[-4.5e-5, -1e-5, 1e-5, 4.5e-5] {
            let s = w + d;
            let mut doc = Document::new();
            let ch = st.build(&mut doc, s);
            let res = build_exact(&doc.tagged_solid_of(ch).unwrap());
            writeln!(f, "{}", format_row(&format!("{label}_d{d:+.6}"), &res, Some(st.hand(s)))).unwrap();
        }
    }
}
