//! Probe (not committed): Shells on Lofts sketched far out, against the hand figure and against the same
//! Shell sketched at the origin, moved by hand. A Loft's own place is not applied (see `landing`).
//! Each case is written to `R7B_CASES` before it is built; rows go to stdout. Serial: one case at a
//! time, so the process's CPU between two reads is the case's.
use solid_engine::{shown_step, rounded_within, FacePick, Mesh, MeshEngine, Outline, Plane, Segment, SketchFrame};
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
    MeshEngine::new().build_within(&s, Duration::from_secs(120)).map_err(|e| e.message)
}

extern "C" { fn getrusage(who: i32, usage: *mut [i64; 18]) -> i32; }
fn cpu() -> f64 {
    let mut u = [0i64; 18];
    unsafe { getrusage(0, &mut u); }
    let us = |i: usize| (u[i + 1] & 0xffff_ffff) as f64 * 1e-6 + u[i] as f64;
    us(0) + us(2)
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


struct Probe { cases: std::fs::File }
impl Probe {
    fn new() -> Self {
        Probe { cases: std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("R8_CASES").unwrap()).unwrap() }
    }
    /// One case: `base` built at the origin first, then `moved` (the same Shell, its Loft placed
    /// at `at`), each written to the cases file before it is built.
    fn case(&mut self, group: &str, case: String, base: solid_engine::Solid, moved: solid_engine::Solid, at: [f64; 3], volume: f64, area: f64) {
        // `R8_FROM`: skip every case before the one of this label (a run cut short goes on).
        if let Ok(from) = std::env::var("R8_FROM") {
            static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if case == from { STARTED.store(true, std::sync::atomic::Ordering::SeqCst); }
            if !STARTED.load(std::sync::atomic::Ordering::SeqCst) { return; }
        }
        if let Ok(only) = std::env::var("R8_ONLY") {
            if !std::fs::read_to_string(only).unwrap().lines().any(|l| l == format!("{group}\t{case}")) { return; }
        }
        writeln!(self.cases, "{group}\t{case}\tbase").unwrap();
        self.cases.sync_data().unwrap();
        let reference = final_answer(base).ok().map(|m| m.shown_centre(0.));
        writeln!(self.cases, "{group}\t{case}\tmoved").unwrap();
        self.cases.sync_data().unwrap();
        let before = cpu();
        let r = final_answer(moved);
        let spent = cpu() - before;
        let row = match r {
            Err(e) => format!("refused\t-\t-\t-\t-\t-\t-\t-\t-\t{e}"),
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let (vw, vs) = (rounded_within(v.value, v.error), shown_step(v.error));
                let (aw, as_) = (rounded_within(a.value, a.error), shown_step(a.error));
                let (c, ce) = m.shown_centre(0.);
                let cs = shown_step(ce);
                // Against the origin's centre moved by `at`, with that centre's own doubt.
                let cmiss = match reference {
                    Some((c0, e0)) => (0..3).map(|k| ((rounded_within(c[k], ce) - (c0[k] + at[k])).abs() - e0).max(0.) / cs).fold(0., f64::max),
                    None => f64::NAN,
                };
                let apart = (0..3).map(|k| f64::from_bits(c[k].abs().to_bits() + 1) - c[k].abs()).fold(0., f64::max);
                format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    if m.exact { "built exact" } else { "built about" },
                    (vw - volume).abs() / vs, vs, (aw - area).abs() / as_, as_, cmiss, cs,
                    format!("{:.6}/{:.6}", vw, volume), format!("{:.6}/{:.6}", aw, area),
                    if cs < apart { "CENTRE-FINER-THAN-DOUBLES" } else { "" })
            }
        };
        println!("ROW\t{group}\t{case}\t{row}\t{spent:.3}");
    }
}

fn scales() -> Vec<f64> { std::env::var("R8_SCALES").map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![1., 10., 100., 1e3, 1e4, 1e5, 1e6]) }
fn places() -> Vec<f64> { std::env::var("R8_PLACES").map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![9.87654321e7]) }
/// A place that is no multiple of the size, on every axis.
fn far(p: f64) -> [f64; 3] { [p, -p * 0.61803, p * 0.2971] }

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
                        for place in places() {
                            let at = far(place);
                            for (wname, t) in [("scaled", k * walls[cell % 4]), ("0.05", 0.05), ("0.5", 0.5)] {
                                let make = |shift: [f64; 3]| -> Option<(Document, solid_model::ItemId)> {
                                    let frame = SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] };
                                    let (u, _, w) = frame.axes();
                                    let mut doc = Document::new();
                                    let mut ids = Vec::new();
                                    let centre = |i: usize| -> [f64; 3] { let j = i as f64 / (n - 1) as f64; std::array::from_fn(|c| shift[c] + k * (u[c] * lean * j + w[c] * RISE * j)) };
                                    for i in 0..n {
                                        let id = doc.add_sketch_placed(Plane::Xy, centre(i), [0.; 3])?;
                                        let (a, b) = (k * f.widths[i] / 2., k * f.depths[i] / 2.);
                                        let mut corners = vec![[-a, -b], [a, -b], [a, b], [-a, b]];
                                        if f.extra && i == 0 { corners.insert(1, [0., -b]); }
                                        doc.try_sketch_add(id, Outline::Path { start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect() }).ok()?;
                                        ids.push(id);
                                    }
                                    let loft = doc.loft(&ids).ok()?;
                                    let s = |q: [f64; 3]| -> [f64; 3] { q };
                                    let top = FacePick { point: s(centre(n - 1)), normal: w };
                                    let bottom = FacePick { point: s(centre(0)), normal: w.map(|c| -c) };
                                    let m = (lean + (f.widths[1] - f.widths[0]) / 2.) / RISE;
                                    let right = FacePick {
                                        point: s(std::array::from_fn(|c| shift[c] + k * (u[c] * (lean / 2. + (f.widths[0] + f.widths[1]) / 4.) + w[c] * RISE / 2.))),
                                        normal: std::array::from_fn(|c| (u[c] - m * w[c]) / m.hypot(1.)),
                                    };
                                    let picks = match open { Open::Top => vec![top], Open::Bottom => vec![bottom], Open::Both => vec![top, bottom], Open::Right => vec![right] };
                                    let shell = doc.shell_faces(loft, t, picks)?;
                                    Some((Document::from_json(&doc.to_json()).unwrap(), shell))
                                };
                                let label = format!("{} n{n} lean{lean} {open:?} k{k} far{place} wall {wname} {t}", f.name);
                                let (Some((d0, s0)), Some((d1, s1))) = (make([0.; 3]), make(at)) else { println!("ROW\tfamily\t{label}\tdocument refused"); continue };
                                let (hv, ha) = hand(f, n, lean, t / k, open);
                                p.case("family", label, d0.tagged_solid_of(s0).unwrap(), d1.tagged_solid_of(s1).unwrap(), at, k * k * k * hv, k * k * ha);
                            }
                        }
                    }
                }
            }
        }
    }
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
                for place in places() {
                    let at = far(place);
                    for (wname, t) in [("scaled", k * walls[cell % 3]), ("0.05", 0.05), ("0.5", 0.5)] {
                        let make = |shift: [f64; 3]| -> Option<(Document, solid_model::ItemId)> {
                            let mut doc = Document::new();
                            let mut ids = Vec::new();
                            for (j, dims) in [(0., a), (1., b)] {
                                let id = doc.add_sketch_placed(Plane::Xy, [shift[0] + k * j * lean, shift[1], shift[2] + k * j * RISE], [0.; 3])?;
                                let corners: Vec<[f64; 2]> = l_corners(dims[0], dims[1], dims[2], dims[3]).into_iter().map(|p| p.map(|c| k * c)).collect();
                                doc.try_sketch_add(id, Outline::Path { start: corners[0], segments: corners[1..].iter().map(|&to| Segment::Line { to }).collect() }).ok()?;
                                ids.push(id);
                            }
                            let loft = doc.loft(&ids).ok()?;
                            let point = [k * (lean - b[0] / 4.) + shift[0], -k * b[1] / 4. + shift[1], k * RISE + shift[2]];
                            let shell = doc.shell(loft, t, Some(FacePick { point, normal: [0., 0., 1.] }))?;
                            Some((Document::from_json(&doc.to_json()).unwrap(), shell))
                        };
                        let label = format!("{a:?}-{b:?} lean{lean} k{k} far{place} wall {wname} {t}");
                        let (Some((d0, s0)), Some((d1, s1))) = (make([0.; 3]), make(at)) else { println!("ROW\tl\t{label}\tdocument refused"); continue };
                        let (hv, ha) = l_hand(a, b, lean, t / k);
                        p.case("l", label, d0.tagged_solid_of(s0).unwrap(), d1.tagged_solid_of(s1).unwrap(), at, k * k * k * hv, k * k * ha);
                    }
                }
            }
        }
    }
}

/// Where the Loft's place lands: the stock's middle as built, for one Loft placed at `far(p)`.
#[test]
fn landing() {
    let Ok(p) = std::env::var("R8_LANDING") else { return };
    let at = far(p.parse().unwrap());
    let mut doc = Document::new();
    let mut ids = Vec::new();
    for (j, (w, h)) in [(0., (40., 20.)), (1., (30., 20.))] {
        let id = doc.add_sketch_placed(Plane::Xy, [0., 0., j * RISE], [0.; 3]).unwrap();
        let (a, b) = (w / 2., h / 2.);
        doc.try_sketch_add(id, Outline::Path { start: [-a, -b], segments: [[a, -b], [a, b], [-a, b]].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
        ids.push(id);
    }
    let loft = doc.loft(&ids).unwrap();
    doc.set_position(loft, at);
    let shell = doc.shell(loft, 0.5, Some(FacePick { point: [at[0], at[1], at[2] + RISE], normal: [0., 0., 1.] })).unwrap();
    let m = final_answer(doc.tagged_solid_of(loft).unwrap()).unwrap();
    println!("LANDING stock centre {:?} (asked {:?}) volume {}", m.centre, at, m.volume);
    let s = final_answer(doc.tagged_solid_of(shell).unwrap());
    match s { Ok(s) => println!("LANDING shell centre {:?} volume {} exact {}", s.centre, s.volume, s.exact), Err(e) => println!("LANDING shell refused: {e}") }
}
