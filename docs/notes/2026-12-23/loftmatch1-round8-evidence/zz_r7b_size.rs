//! Probe (not committed): Shells on Lofts from scale 100 to 10,000,000 against the hand figure.
//! Each case is written to `R7B_CASES` before it is built; rows go to stdout. Serial: one case at a
//! time, so the process's CPU between two reads is the case's.
use solid_engine::{shown_step, rounded_within, FacePick, Mesh, Outline, Plane, Segment, SketchFrame};
use solid_model::Document;
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

const RISE: f64 = 25.;

struct Family { name: &'static str, widths: [f64; 4], depths: [f64; 4], extra: bool }

const FAMILIES: [Family; 4] = [
    Family { name: "F0", widths: [40., 30., 20., 20.], depths: [20., 20., 20., 30.], extra: false },
    Family { name: "F1", widths: [40., 20., 16., 12.], depths: [20., 20., 16., 12.], extra: true },
    Family { name: "F2", widths: [24., 30., 18., 26.], depths: [12., 16., 20., 14.], extra: false },
    Family { name: "F3", widths: [50., 46., 38., 36.], depths: [10., 18., 22., 30.], extra: false },
];

fn stock(w: &[f64], h: &[f64]) -> f64 {
    let dz = RISE / (w.len() - 1) as f64;
    (0..w.len() - 1).map(|i| dz * (w[i] * h[i] + (w[i] + w[i + 1]) * (h[i] + h[i + 1]) + w[i + 1] * h[i + 1]) / 6.).sum()
}

/// The stock's surface: two ends and each band's four planar trapezoids.
fn stock_area(w: &[f64], h: &[f64], lean: f64) -> f64 {
    let n = w.len();
    let dz = RISE / (n - 1) as f64;
    let dc = lean / (n - 1) as f64;
    let mut a = w[0] * h[0] + w[n - 1] * h[n - 1];
    for i in 0..n - 1 {
        let ys = (w[i] + w[i + 1]) / 2. * dz.hypot((h[i + 1] - h[i]) / 2.);
        a += 2. * ys;
        for sign in [-1., 1.] {
            a += (h[i] + h[i + 1]) / 2. * dz.hypot(dc + sign * (w[i + 1] - w[i]) / 2.);
        }
    }
    a
}

/// The reviewer's `rect` cavity between `lo` and `hi`; returns (volume, side areas by side
/// [left, right, front, back], section area at lo, at hi).
fn cavity(w: &[f64], h: &[f64], lean: f64, t: f64, lo: f64, hi: f64, open_right: bool) -> (f64, [f64; 4], f64, f64) {
    let n = w.len();
    let dz = RISE / (n - 1) as f64;
    let mut stops = vec![lo, hi];
    let mut edges: Vec<Vec<(f64, f64, f64)>> = Vec::new();
    for (dims, delta) in [(w, lean), (h, 0.)] {
        for sign in [-1., 1.] {
            let t = if open_right && edges.len() == 1 { 0. } else { t };
            let mut line: Vec<(f64, f64, f64)> = Vec::new();
            for i in 0..n - 1 {
                let m = delta / RISE + sign * (dims[i + 1] - dims[i]) / (2. * dz);
                let b = delta * i as f64 / (n - 1) as f64 + sign * (dims[i] / 2. - t * m.hypot(1.)) - m * i as f64 * dz;
                if line.last().is_some_and(|l| (l.1 - m).abs() < 1e-12) { continue; }
                let z = line.last().map_or(-1e10, |l| (l.2 - b) / (m - l.1));
                if lo < z && z < hi { stops.push(z); }
                line.push((z, m, b));
            }
            edges.push(line);
        }
    }
    let at = |k: usize, z: f64| { let l = edges[k].iter().rev().find(|l| l.0 <= z).unwrap(); (l.1 * z + l.2, l.1) };
    let area = |z: f64| { let [a, b, c, d] = [0, 1, 2, 3].map(|k| at(k, z).0); (b - a) * (d - c) };
    // A side's face: its length across times the slant, per unit height.
    // The slope is the piece's in the middle of the interval: it jumps where two pieces meet.
    let side = |k: usize, z: f64, middle: f64| {
        let [a, b, c, d] = [0, 1, 2, 3].map(|k| at(k, z).0);
        let length = if k < 2 { d - c } else { b - a };
        length * at(k, middle).1.hypot(1.)
    };
    stops.sort_by(f64::total_cmp);
    let simpson = |f: &dyn Fn(f64, f64) -> f64| -> f64 { stops.windows(2).map(|s| { let m = (s[0] + s[1]) / 2.; (s[1] - s[0]) * (f(s[0], m) + 4. * f(m, m) + f(s[1], m)) / 6. }).sum() };
    let volume = simpson(&|z, _| area(z));
    let sides = [0, 1, 2, 3].map(|k| simpson(&|z, m| side(k, z, m)));
    (volume, sides, area(lo), area(hi))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Open { Top, Bottom, Both, Right }

/// Volume and area by hand.
fn hand(f: &Family, n: usize, lean: f64, t: f64, open: Open) -> (f64, f64) {
    let (w, h) = (&f.widths[..n], &f.depths[..n]);
    let lo = if matches!(open, Open::Bottom | Open::Both) { 0. } else { t };
    let hi = if matches!(open, Open::Top | Open::Both) { RISE } else { RISE - t };
    let right = open == Open::Right;
    let (v, sides, at_lo, at_hi) = cavity(w, h, lean, t, lo, hi, right);
    let mut area = stock_area(w, h, lean);
    let walls: f64 = sides.iter().enumerate().map(|(k, s)| if right && k == 1 { -s } else { *s }).sum();
    area += walls;
    area += if matches!(open, Open::Bottom | Open::Both) { -at_lo } else { at_lo };
    area += if matches!(open, Open::Top | Open::Both) { -at_hi } else { at_hi };
    (stock(w, h) - v, area)
}

fn hang() -> Duration { Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap()) }

fn final_answer(s: solid_engine::Solid) -> Result<Arc<Mesh>, String> {
    solid_engine::MeshEngine::new().build_within(&s, Duration::from_secs(120)).map_err(|e| e.message)
}

extern "C" { fn getrusage(who: i32, usage: *mut [i64; 18]) -> i32; }
fn cpu() -> f64 {
    let mut u = [0i64; 18];
    unsafe { getrusage(0, &mut u); }
    let us = |i: usize| (u[i + 1] & 0xffff_ffff) as f64 * 1e-6 + u[i] as f64;
    us(0) + us(2)
}

struct Probe { cases: std::fs::File }
impl Probe {
    fn new() -> Self {
        Probe { cases: std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("R7B_CASES").unwrap()).unwrap() }
    }
    /// Measures one case: written to the cases file first, then built; a row to stdout.
    fn case(&mut self, group: &str, case: String, s: solid_engine::Solid, volume: f64, area: f64, size: [f64; 3], whole: f64) {
        if let Ok(only) = std::env::var("R7B_ONLY") {
            if !std::fs::read_to_string(only).unwrap().lines().any(|l| l == format!("{group}\t{case}")) { return; }
        }
        writeln!(self.cases, "{group}\t{case}").unwrap();
        self.cases.sync_data().unwrap();
        let before = cpu();
        let r = final_answer(s);
        let spent = cpu() - before;
        let row = match r {
            Err(e) => format!("refused\t-\t-\t-\t-\t-\t-\t-\t{e}"),
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let (vw, vs) = (rounded_within(v.value, v.error), shown_step(v.error));
                let (aw, as_) = (rounded_within(a.value, a.error), shown_step(a.error));
                let sz = m.shown_size(0.);
                let mut sorted_hand = size; sorted_hand.sort_by(f64::total_cmp);
                let mut got: Vec<(f64, f64)> = sz.iter().map(|b| (b.value, b.error)).collect(); got.sort_by(|a, b| a.0.total_cmp(&b.0));
                let size_miss = (0..3).map(|i| {
                    let step = shown_step(got[i].1);
                    (rounded_within(got[i].0, got[i].1) - sorted_hand[i]).abs() / step
                }).fold(0., f64::max);
                let stockish = (m.volume - whole).abs() <= 1e-9 * whole;
                format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    if m.exact { "built exact" } else { "built about" },
                    (vw - volume).abs() / vs, vs, (aw - area).abs() / as_, as_, size_miss,
                    format!("{:.6}/{:.6}", vw, volume), format!("{:.6}/{:.6}", aw, area),
                    if stockish { "STOCK" } else { "" })
            }
        };
        println!("ROW\t{group}\t{case}\t{row}\t{spent:.3}");
    }
}

fn scales() -> Vec<f64> { std::env::var("R7B_SCALES").map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![100., 1e3, 1e4, 1e5, 1e6, 1e7]) }
fn places(k: f64) -> [(&'static str, [f64; 3]); 2] {
    [("origin", [0.; 3]), ("away", [8192.125 + 61.5 * k, -1000.5 - 37.25 * k, 300.25 + 20.125 * k])]
}

#[test]
fn families() {
    let mut p = Probe::new();
    for (fi, f) in FAMILIES.iter().enumerate() {
        let walls = [0.6, 0.9, 1.7, 2.6];
        let mut cell = fi;
        for n in 2..=4 {
            for lean in [0., 10.] {
                for open in [Open::Top, Open::Bottom, Open::Both, Open::Right] {
                    if open == Open::Right && n > 2 { continue; }
                    for k in scales() {
                        cell += 1;
                        for (pname, at) in places(k) {
                            'case: for (wname, t) in [("scaled", k * walls[cell % 4]), ("0.05", 0.05), ("0.5", 0.5)] {
                                let frame = SketchFrame { plane: Plane::Xy, position: at, rotation: [0.; 3] };
                                let (u, _, w) = frame.axes();
                                let mut doc = Document::new();
                                let mut ids = Vec::new();
                                let centre = |i: usize| -> [f64; 3] { let j = i as f64 / (n - 1) as f64; std::array::from_fn(|c| at[c] + k * (u[c] * lean * j + w[c] * RISE * j)) };
                                for i in 0..n {
                                    let Some(id) = doc.add_sketch_placed(Plane::Xy, centre(i), [0.; 3]) else { println!("ROW\tfamily\t{} n{n} lean{lean} {open:?} k{k} {pname} wall {wname} {t}\tdocument refused: sketch place", f.name); continue 'case };
                                    let (a, b) = (k * f.widths[i] / 2., k * f.depths[i] / 2.);
                                    let mut corners = vec![[-a, -b], [a, -b], [a, b], [-a, b]];
                                    if f.extra && i == 0 { corners.insert(1, [0., -b]); }
                                    if let Err(e) = doc.try_sketch_add(id, Outline::Path { start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect() }) { println!("ROW\tfamily\t{} n{n} lean{lean} {open:?} k{k} {pname} wall {wname} {t}\tdocument refused: {e:?}", f.name); continue 'case }
                                    ids.push(id);
                                }
                                let Some(loft) = doc.loft(&ids).ok() else { println!("ROW\tfamily\t{} n{n} lean{lean} {open:?} k{k} {pname} wall {wname} {t}\tdocument refused: loft", f.name); continue 'case };
                                let top = FacePick { point: centre(n - 1), normal: w };
                                let bottom = FacePick { point: centre(0), normal: w.map(|c| -c) };
                                let m = (lean + (f.widths[1] - f.widths[0]) / 2.) / RISE;
                                let right = FacePick {
                                    point: std::array::from_fn(|c| at[c] + k * (u[c] * (lean / 2. + (f.widths[0] + f.widths[1]) / 4.) + w[c] * RISE / 2.)),
                                    normal: std::array::from_fn(|c| (u[c] - m * w[c]) / m.hypot(1.)),
                                };
                                let picks = match open { Open::Top => vec![top], Open::Bottom => vec![bottom], Open::Both => vec![top, bottom], Open::Right => vec![right] };
                                let Some(shell) = doc.shell_faces(loft, t, picks) else { println!("ROW\tfamily\t{} n{n} lean{lean} {open:?} k{k} {pname} wall {wname} {t}\tdocument refused", f.name); continue };
                                let saved = Document::from_json(&doc.to_json()).unwrap();
                                let (hv, ha) = hand(f, n, lean, t / k, open);
                                let xs: Vec<f64> = (0..n).flat_map(|i| { let c = lean * i as f64 / (n - 1) as f64; [c - f.widths[i] / 2., c + f.widths[i] / 2.] }).collect();
                                let size = [k * (xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min)), k * f.depths[..n].iter().cloned().fold(0., f64::max), k * RISE];
                                p.case("family", format!("{} n{n} lean{lean} {open:?} k{k} {pname} wall {wname} {t}", f.name), saved.tagged_solid_of(shell).unwrap(), k * k * k * hv, k * k * ha, size, k * k * k * stock(&f.widths[..n], &f.depths[..n]));
                            }
                        }
                    }
                }
            }
        }
    }
}

fn l_corners(w: f64, h: f64, nw: f64, nh: f64) -> Vec<[f64; 2]> {
    vec![[-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2. - nh], [w / 2. - nw, h / 2. - nh], [w / 2. - nw, h / 2.], [-w / 2., h / 2.]]
}

/// A Loft of two Ls opened at the top, by hand: volume and area.
fn l_hand(a: [f64; 4], b: [f64; 4], lean: f64, t: f64) -> (f64, f64) {
    let sides = [(-a[0] / 2., -b[0] / 2. + lean, -1.), (a[0] / 2., b[0] / 2. + lean, 1.), (a[0] / 2. - a[2], b[0] / 2. - b[2] + lean, 1.),
        (-a[1] / 2., -b[1] / 2., -1.), (a[1] / 2., b[1] / 2., 1.), (a[1] / 2. - a[3], b[1] / 2. - b[3], 1.)];
    let lines = |z: f64, t: f64| sides.map(|(p, q, sign)| { let m = (q - p) / RISE; (p + m * z - sign * t * m.hypot(1.), m.hypot(1.)) });
    let area = |z: f64, t: f64| { let [l, r, nv, bottom, top, nh] = lines(z, t).map(|x| x.0); (r - l) * (top - bottom) - (r - nv) * (top - nh) };
    let walls = |z: f64, t: f64| {
        let s = lines(z, t);
        let [l, r, nv, bottom, top, nh] = s.map(|x| x.0);
        let lengths = [top - bottom, nh - bottom, top - nh, r - l, nv - l, r - nv];
        (0..6).map(|i| lengths[i] * s[i].1).sum::<f64>()
    };
    let simpson = |f: &dyn Fn(f64) -> f64, lo: f64| (RISE - lo) * (f(lo) + 4. * f((lo + RISE) / 2.) + f(RISE)) / 6.;
    let volume = simpson(&|z| area(z, 0.), 0.) - simpson(&|z| area(z, t), t);
    let surface = simpson(&|z| walls(z, 0.), 0.) + area(0., 0.) + area(RISE, 0.) - area(RISE, t) + simpson(&|z| walls(z, t), t) + area(t, t);
    (volume, surface)
}

#[test]
fn ls() {
    let mut p = Probe::new();
    let walls = [0.6, 1.3, 2.2];
    let mut cell = 0;
    for (a, b) in [([40., 30., 15., 12.], [30., 24., 10., 10.]), ([36., 28., 12., 10.], [28., 30., 14., 8.]), ([30., 30., 10., 10.], [30., 30., 10., 10.])] {
        for lean in [0., 10.] {
            for k in scales() {
                cell += 1;
                for (pname, at) in places(k) {
                    'case: for (wname, t) in [("scaled", k * walls[cell % 3]), ("0.05", 0.05), ("0.5", 0.5)] {
                        let frame = SketchFrame { plane: Plane::Xy, position: at, rotation: [0.; 3] };
                        let (u, v, w) = frame.axes();
                        let mut doc = Document::new();
                        let mut ids = Vec::new();
                        for (j, dims) in [(0., a), (1., b)] {
                            let centre: [f64; 3] = std::array::from_fn(|c| at[c] + k * j * (u[c] * lean + w[c] * RISE));
                            let Some(id) = doc.add_sketch_placed(Plane::Xy, centre, [0.; 3]) else { println!("ROW\tl\t{a:?}-{b:?} lean{lean} k{k} {pname} wall {wname} {t}\tdocument refused: sketch place"); continue 'case };
                            let corners: Vec<[f64; 2]> = l_corners(dims[0], dims[1], dims[2], dims[3]).into_iter().map(|p| p.map(|c| k * c)).collect();
                            if let Err(e) = doc.try_sketch_add(id, Outline::Path { start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect() }) { println!("ROW\tl\t{a:?}-{b:?} lean{lean} k{k} {pname} wall {wname} {t}\tdocument refused: {e:?}"); continue 'case }
                            ids.push(id);
                        }
                        let Some(loft) = doc.loft(&ids).ok() else { println!("ROW\tl\t{a:?}-{b:?} lean{lean} k{k} {pname} wall {wname} {t}\tdocument refused: loft"); continue 'case };
                        let point = std::array::from_fn(|c| at[c] + k * (u[c] * (lean - b[0] / 4.) - v[c] * b[1] / 4. + w[c] * RISE));
                        let Some(shell) = doc.shell(loft, t, Some(FacePick { point, normal: w })) else { println!("ROW\tl\t{a:?}-{b:?} lean{lean} k{k} {pname} wall {wname} {t}\tdocument refused"); continue };
                        let saved = Document::from_json(&doc.to_json()).unwrap();
                        let (hv, ha) = l_hand(a, b, lean, t / k);
                        let whole = k * k * k * RISE * { let ar = |d: [f64; 4]| d[0] * d[1] - d[2] * d[3]; let mid: [f64; 4] = std::array::from_fn(|i| (a[i] + b[i]) / 2.); (ar(a) + 4. * ar(mid) + ar(b)) / 6. };
                        let xs = [-a[0] / 2., a[0] / 2., lean - b[0] / 2., lean + b[0] / 2.];
                        let size = [k * (xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min)), k * a[1].max(b[1]), k * RISE];
                        p.case("l", format!("{a:?}-{b:?} lean{lean} k{k} {pname} wall {wname} {t}"), saved.tagged_solid_of(shell).unwrap(), k * k * k * hv, k * k * ha, size, whole);
                    }
                }
            }
        }
    }
}

#[test]
fn turned() {
    let mut p = Probe::new();
    for degrees in [1e-7, 1e-6] {
        for k in scales() {
            for (pname, at) in places(k) {
                'case: for (wname, t) in [("scaled", k * 1.), ("0.05", 0.05), ("0.5", 0.5)] {
                    let (side, height) = (30. * k, RISE * k);
                    let mut doc = Document::new();
                    let mut ids = Vec::new();
                    let theta = f64::to_radians(degrees);
                    for (j, turn) in [(0., 0.), (1., theta)] {
                        let centre = [at[0], at[1], at[2] + j * height];
                        let Some(id) = doc.add_sketch_placed(Plane::Xy, centre, [0.; 3]) else { println!("ROW\tturned\t{degrees} k{k} {pname} wall {wname} {t}\tdocument refused: sketch place"); continue 'case };
                        let (sin, cos) = f64::sin_cos(turn);
                        let h = side / 2.;
                        let corners: Vec<[f64; 2]> = [[-h, -h], [h, -h], [h, h], [-h, h]].iter().map(|&[x, y]| [x * cos - y * sin, x * sin + y * cos]).collect();
                        if let Err(e) = doc.try_sketch_add(id, Outline::Path { start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect() }) { println!("ROW\tturned\t{degrees} k{k} {pname} wall {wname} {t}\tdocument refused: {e:?}"); continue 'case }
                        ids.push(id);
                    }
                    let Some(loft) = doc.loft(&ids).ok() else { println!("ROW\tturned\t{degrees} k{k} {pname} wall {wname} {t}\tdocument refused: loft"); continue 'case };
                    let Some(shell) = doc.shell(loft, t, Some(FacePick { point: [at[0], at[1], at[2] + height], normal: [0., 0., 1.] })) else { println!("ROW\tturned\t{degrees} k{k} {pname} wall {wname} {t}\tdocument refused"); continue };
                    let saved = Document::from_json(&doc.to_json()).unwrap();
                    // The ruled solid: its section at s is the square scaled by |1 - s + s e^(i theta)|.
                    let f2 = |s: f64| 1. - 2. * s * (1. - s) * (1. - theta.cos());
                    let outer = side * side * height * (1. - (1. - theta.cos()) / 3.);
                    let steps = 2000;
                    let inner: f64 = (0..steps).map(|i| {
                        let z = |q: f64| t + (height - t) * q;
                        let g = |q: f64| { let c = side * f2(z(q) / height).sqrt() - 2. * t; c * c };
                        let (a, b) = (i as f64 / steps as f64, (i + 1) as f64 / steps as f64);
                        (height - t) * (b - a) * (g(a) + 4. * g((a + b) / 2.) + g(b)) / 6.
                    }).sum();
                    let c = side - 2. * t;
                    let area = 4. * side * height + side * side + (side * side - c * c) + 4. * c * (height - t) + c * c;
                    p.case("turned", format!("{degrees} k{k} {pname} wall {wname} {t}"), saved.tagged_solid_of(shell).unwrap(), outer - inner, area, [side * (theta.cos() + theta.sin()), side * (theta.cos() + theta.sin()), height], outer);
                }
            }
        }
    }
}

#[test]
fn stocks() {
    for f in &FAMILIES {
        for n in 2..=4 {
            for lean in [0., 10.] {
                let mut doc = Document::new();
                let mut ids = Vec::new();
                for i in 0..n {
                    let j = i as f64 / (n - 1) as f64;
                    let id = doc.add_sketch_placed(Plane::Xy, [lean * j, 0., RISE * j], [0.; 3]).unwrap();
                    let (a, b) = (f.widths[i] / 2., f.depths[i] / 2.);
                    let corners = vec![[-a, -b], [a, -b], [a, b], [-a, b]];
                    doc.try_sketch_add(id, Outline::Path { start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
                    ids.push(id);
                }
                let loft = doc.loft(&ids).unwrap();
                let m = final_answer(doc.tagged_solid_of(loft).unwrap()).unwrap();
                let a = m.shown_area(0.);
                println!("STOCK {} n{n} lean{lean}: area {} (+{} facets, error {}) hand {}; volume {} hand {}; exact {} triangles {}", f.name, m.area, a.value - m.area, a.error, stock_area(&f.widths[..n], &f.depths[..n], lean), m.volume, stock(&f.widths[..n], &f.depths[..n]), m.exact, m.indices.len() / 3);
            }
        }
    }
}

/// One L Shell's faces: `R7B_L` = "k,t,lean,pair".
#[test]
fn l_faces() {
    let Ok(spec) = std::env::var("R7B_L") else { return };
    let v: Vec<f64> = spec.split(',').map(|x| x.parse().unwrap()).collect();
    let (k, t, lean, pair) = (v[0], v[1], v[2], v[3] as usize);
    let (a, b) = [([40., 30., 15., 12.], [30., 24., 10., 10.]), ([36., 28., 12., 10.], [28., 30., 14., 8.]), ([30., 30., 10., 10.], [30., 30., 10., 10.])][pair];
    let mut doc = Document::new();
    let mut ids = Vec::new();
    for (j, dims) in [(0., a), (1., b)] {
        let id = doc.add_sketch_placed(Plane::Xy, [k * j * lean, 0., k * j * RISE], [0.; 3]).unwrap();
        let corners: Vec<[f64; 2]> = l_corners(dims[0], dims[1], dims[2], dims[3]).into_iter().map(|p| p.map(|c| k * c)).collect();
        doc.try_sketch_add(id, Outline::Path { start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
        ids.push(id);
    }
    let loft = doc.loft(&ids).unwrap();
    let shell = doc.shell(loft, t, Some(FacePick { point: [k * (lean - b[0] / 4.), -k * b[1] / 4., k * RISE], normal: [0., 0., 1.] })).unwrap();
    let m = final_answer(doc.tagged_solid_of(shell).unwrap()).unwrap();
    let (hv, ha) = l_hand(a, b, lean, t / k);
    println!("L k{k} t{t} lean{lean} pair{pair}: volume {} (shown {:?}) hand {}; area {} hand {}; faces {} triangles {} exact {}", m.volume, m.shown_volume(0.).value, k * k * k * hv, m.area, k * k * ha, m.face_info.len(), m.indices.len() / 3, m.exact);
    for f in &m.face_info { println!("  face area {:.4} normal {:?} middle {:?}", f.area, f.normal.map(|n| n.map(|c| (c * 1e4).round() / 1e4)), f.middle.map(|c| (c * 1e3).round() / 1e3)); }
}
