//! A Shell's inside corner between two flat faces, built from real documents (decisions N-660,
//! N-702): an L, a U, a T, a stepped block, a cross and two chambers joined by a neck, each all
//! flat or with one curved face (a Hole far from the corner, a Hole within 0.6 and within 1.6
//! walls of it, an outer Fillet, a rounded end), shelled with walls of 0.5, 1, 2 and 4.9 mm and
//! no face, the top or the top and the bottom open. Each row is built with the last allowance
//! and its volume is named against two hand figures: the sharp corner's (the moved planes meet)
//! and the rolled corner's (a cylinder of the wall's radius stands along the corner).
//!
//! The table `main` built (`shell_corners/main.tsv`, recorded on `d15961ed` with
//! `SHELL_CORNERS_RECORD`) is read beside today's, and three counts are asserted row by row:
//! nothing exact on `main` is lost; every L, U, T, stepped block and cross with a Hole or an
//! outer Fillet at walls of 0.5, 1 and 2 is exact and sharp; and the rows that stay rolled are
//! exactly those named in [`NECK_ROLLED`] and [`END_ROLLED`], each main's own body to 1e-9 mm³.
//! Every other row is exact and sharp but those of [`NOT_EXACT`], which are built as on `main`
//! (the same volume and words); a flat stock's row is main's. The rows that `main` did not build
//! exact and today's code does are printed.
//!
//! `SHELL_CORNERS_RECORD=<folder>` writes each stock's rows to `<folder>/<stock>.tsv` and
//! asserts nothing (a recording of the table as it is built).
#[path = "support/last_allowance.rs"]
mod last_allowance;
use last_allowance::LastAllowance;
use solid_engine::{FacePick, Outline, Plane, Segment};
use solid_model::{Document, ItemId};

/// The hand figures, from the stock's outline (the method of the measurement's `hand.py`,
/// `shellcorner1` stage 1, written again here). Every stock is a prism 10 high on z = 0.
mod hand {
    use std::f64::consts::PI;

    /// `∫₀ˣ √(r² − u²) du`, `x` held to `[−r, r]`.
    pub fn disk(r: f64, x: f64) -> f64 {
        let x = x.clamp(-r, r);
        (x * (r * r - x * x).max(0.).sqrt() + r * r * (x / r).asin()) / 2.
    }

    /// Adaptive Simpson, to `1e-10`, at most 26 halvings deep.
    pub fn integral(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
        #[allow(clippy::too_many_arguments)]
        fn step(f: &dyn Fn(f64) -> f64, x: f64, y: f64, l: f64, m: f64, r: f64, e: f64, depth: u32) -> f64 {
            let h = (y - x) / 4.;
            let (u, v) = (f(x + h), f(y - h));
            let whole = h * (l + 4. * u + 2. * m + 4. * v + r) / 3.;
            let error = whole - 2. * h * (l + 4. * m + r) / 3.;
            if depth == 0 || error.abs() < 15. * e {
                return whole + error / 15.;
            }
            let c = (x + y) / 2.;
            step(f, x, c, l, u, m, e / 2., depth - 1) + step(f, c, y, m, v, r, e / 2., depth - 1)
        }
        step(f, a, b, f(a), f((a + b) / 2.), f(b), 1e-10, 26)
    }

    /// The outline's area, its perimeter and how many of its corners are re-entrant.
    pub fn outline_measures(points: &[[f64; 2]]) -> (f64, f64, usize) {
        let n = points.len();
        let (mut twice_area, mut perimeter, mut reflex) = (0., 0., 0);
        for i in 0..n {
            let [a, b, c] = [points[i], points[(i + 1) % n], points[(i + 2) % n]];
            twice_area += a[0] * b[1] - b[0] * a[1];
            perimeter += (b[0] - a[0]).hypot(b[1] - a[1]);
            // counter-clockwise: a right turn at b is a re-entrant corner
            if (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) < 0. {
                reflex += 1;
            }
        }
        (twice_area / 2., perimeter, reflex)
    }

    pub struct Figures {
        pub sharp: f64,
        pub rolled: f64,
    }

    /// The figures of `stock` (its outline `points`) with `feature`, shelled `t` with `open`
    /// faces open. The cavity is the section inset by `t` times its depth `10 − (2 − open) t`.
    /// Inset with sharp corners, a rectilinear outline keeps `A − P t + 4 t²` (four more convex
    /// corners than re-entrant ones); the neck's two chambers are `20 − 2t` square and its
    /// passage `2 − 2t` wide and `10 + 2t` long, nothing once the walls close it. A rolled corner
    /// adds `∫₀ᵈ (t − √(t² − u²)) du` at each re-entrant corner, `d = t`, or at the neck's mouths
    /// `d = min(t, 1)`, where the two arcs meet on the passage's centreline. An outer Fillet of
    /// 6 takes `(1 − π/4)(6 − t)²` from the section; the rounded end (a half circle of radius 10
    /// for the bottom edge) adds `2t(10 − t) + π(10 − t)²/2`. A Hole of radius 1 through the
    /// stock takes its bore from the stock and from the cavity the part of the disk of radius
    /// `1 + t` round it that lies inside the cavity's section, integrated column by column.
    pub fn figures(stock: char, points: &[[f64; 2]], feature: char, t: f64, open: usize, hole: Option<[f64; 2]>) -> Figures {
        let neck = stock == 'N';
        let (a, p, corners) = outline_measures(points);
        let section = |q: f64| {
            let mut s = if neck { 2. * (20. - 2. * q).powi(2) + (10. + 2. * q) * (2. - 2. * q).max(0.) } else { a - p * q + 4. * q * q };
            if feature == 'R' {
                s -= (1. - PI / 4.) * (6. - q).powi(2);
            }
            if feature == 'E' {
                s += 2. * q * (10. - q) + PI / 2. * (10. - q).powi(2);
            }
            s
        };
        let depth = 10. - (2. - open as f64) * t;
        let mut stock_volume = 10. * section(0.);
        let mut sharp = section(t);
        let d = if neck { t.min(1.) } else { t };
        let mut rolled = sharp + corners as f64 * (t * d - disk(t, d));
        if let Some([x0, y0]) = hole {
            stock_volume -= 10. * PI;
            sharp -= cover(neck, t, x0, y0, false);
            rolled -= cover(neck, t, x0, y0, true);
        }
        Figures { sharp: stock_volume - depth * sharp, rolled: stock_volume - depth * rolled }
    }

    /// The area of the disk of radius `1 + t` round `(x0, y0)` inside the cavity's section,
    /// near the first re-entrant corner, at `(20, 20)` (`(20, 9)` on the neck). Columns `x` from
    /// `t`: up to `20 − t` the cavity runs from `t` to the far wall; past `20` it is the arm
    /// beyond the corner (from `20 + t`; on the neck the passage, `9 + t` to `11 − t`); between,
    /// it starts at `20 + z` (on the neck `9 + z` to `11 − z`), `z = t` for the sharp corner and
    /// `√(t² − (20 − x)²)` for the rolled one (the arc round the corner).
    fn cover(neck: bool, t: f64, x0: f64, y0: f64, rolling: bool) -> f64 {
        let r = 1. + t;
        let column = |x: f64| {
            let g = (r * r - (x - x0).powi(2)).max(0.).sqrt();
            let (lo, hi) = if x <= 20. - t {
                (t, if neck { 20. - t } else { 40. - t })
            } else {
                let z = if rolling && x <= 20. { (t * t - (20. - x).powi(2)).max(0.).sqrt() } else { t };
                if neck {
                    (9. + z, 11. - z)
                } else {
                    (20. + z, 40. - t)
                }
            };
            ((y0 + g).min(hi) - (y0 - g).max(lo)).max(0.)
        };
        let mut cuts = vec![t, 20. - t, 20., 30., x0 - r, x0, x0 + r, 20. - (t * t - 1.).max(0.).sqrt()];
        cuts.retain(|&c| c >= t);
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        cuts.windows(2).map(|w| integral(&column, w[0], w[1])).sum()
    }
}

pub const STOCKS: [char; 6] = ['L', 'U', 'T', 'S', 'X', 'N'];
/// None (`_`), a Hole far from the corner (`F`), a Hole whose bore stands 0.6 walls (`H`) and
/// 1.6 walls (`J`) short of the corner, an outer Fillet of 6 (`R`), a rounded end (`E`).
pub const FEATURES: [char; 6] = ['_', 'F', 'H', 'J', 'R', 'E'];
/// The wall; 4.9 is near the limit of the 10 mm height.
pub const WALLS: [f64; 4] = [0.5, 1., 2., 4.9];
/// How many faces are open: none, the top, the top and the bottom.
pub const OPEN: [usize; 3] = [0, 1, 2];

fn outline(stock: char) -> Vec<[f64; 2]> {
    let p: &[[i32; 2]] = match stock {
        'L' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [0, 40]],
        'U' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 0], [60, 0], [60, 40], [0, 40]],
        'T' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [-20, 40], [-20, 20], [0, 20]],
        'S' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [60, 40], [60, 60], [0, 60]],
        'X' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [20, 40], [20, 60], [0, 60], [0, 40], [-20, 40], [-20, 20], [0, 20]],
        'N' => &[[0, 0], [20, 0], [20, 9], [30, 9], [30, 0], [50, 0], [50, 20], [30, 20], [30, 11], [20, 11], [20, 20], [0, 20]],
        _ => unreachable!(),
    };
    p.iter().map(|a| a.map(f64::from)).collect()
}

/// Where the Hole's bore stands: far from the corner, or its edge 0.6 or 1.6 walls short of
/// the first re-entrant corner, `(20, 20)` (`(20, 9)` on the neck). On the neck at a wall of 2
/// the far Hole is at `(7, 7)`, as in the drilled neck of the app's STEP test.
fn hole_at(stock: char, feature: char, t: f64) -> Option<[f64; 2]> {
    let y = if stock == 'N' { 9. } else { 20. };
    match feature {
        'F' if stock == 'N' && t == 2. => Some([7., 7.]),
        'F' => Some([10., 10.]),
        'H' => Some([19. - 0.6 * t, y]),
        'J' => Some([19. - 1.6 * t, y]),
        _ => None,
    }
}

/// A point of the top face clear of every Hole.
fn top_point(stock: char) -> [f64; 2] {
    if stock == 'N' { [12., 7.] } else { [5., 35.] }
}

pub fn key(stock: char, feature: char, t: f64, open: usize) -> String {
    format!("{stock}{feature}-{t}-{open}")
}

/// The document: the outline sketched on the top plane and extruded 10, the feature, the Shell.
fn document(stock: char, feature: char, t: f64, open: usize) -> (Document, ItemId) {
    let points = outline(stock);
    let mut segments: Vec<Segment> = points[1..].iter().map(|&to| Segment::Line { to }).collect();
    if feature == 'E' {
        segments[0] = Segment::Arc { through: [10., -10.], to: [20., 0.] };
    }
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.sketch_add(sketch, Outline::Path { start: points[0], segments }).unwrap();
    let mut body = doc.extrude(sketch, 10.).unwrap();
    if let Some([x, y]) = hole_at(stock, feature, t) {
        body = doc.hole(body, 2., None, FacePick { point: [x, y, 10.], normal: [0., 0., 1.] }).unwrap();
    }
    if feature == 'R' {
        body = doc.fillet(body, 6., vec![[0., 0., 5.]]).unwrap();
    }
    let [x, y] = top_point(stock);
    let picks = [FacePick { point: [x, y, 10.], normal: [0., 0., 1.] }, FacePick { point: [x, y, 0.], normal: [0., 0., -1.] }];
    let shell = doc.shell_faces(body, t, picks[..open].to_vec()).unwrap();
    (doc, shell)
}

/// What a row's volume is: the sharp figure (`S`), the rolled one (`R`), both when they are the
/// same (`SR`), or neither (`-`), to 0.0005 mm³.
fn figure_class(volume: f64, sharp: f64, rolled: f64) -> &'static str {
    let near = |hand: f64| (volume - hand).abs() <= 5e-4;
    match (near(sharp), near(rolled)) {
        (true, true) => "SR",
        (true, false) => "S",
        (false, true) => "R",
        (false, false) => "-",
    }
}

#[derive(Clone, Debug)]
struct Row {
    key: String,
    exact: bool,
    volume: Option<f64>,
    class: String,
    sharp: f64,
    rolled: f64,
    words: String,
}

impl Row {
    fn line(&self) -> String {
        let volume = self.volume.map_or(String::new(), |v| format!("{v:.9}"));
        format!("{}\t{}\t{volume}\t{}\t{:.9}\t{:.9}\t{}", self.key, if self.exact { "exact" } else { "not" }, self.class, self.sharp, self.rolled, self.words)
    }

    fn parse(line: &str) -> Row {
        let f: Vec<&str> = line.split('\t').collect();
        Row {
            key: f[0].to_owned(),
            exact: f[1] == "exact",
            volume: f[2].parse().ok(),
            class: f[3].to_owned(),
            sharp: f[4].parse().unwrap(),
            rolled: f[5].parse().unwrap(),
            words: f.get(6).copied().unwrap_or("").to_owned(),
        }
    }
}

fn build(engine: &mut LastAllowance, stock: char, feature: char, t: f64, open: usize) -> Row {
    let key = key(stock, feature, t, open);
    let figures = hand::figures(stock, &outline(stock), feature, t, open, hole_at(stock, feature, t));
    let (doc, shell) = document(stock, feature, t, open);
    let recipe = doc.tagged_solid_of(shell).unwrap();
    let (exact, volume, words) = match engine.build(&recipe) {
        Ok(mesh) => (mesh.exact, Some(mesh.volume), mesh.approximation_reason().unwrap_or("").to_owned()),
        Err(e) => (false, None, e.message.clone()),
    };
    let class = match volume {
        Some(v) if exact => figure_class(v, figures.sharp, figures.rolled).to_owned(),
        Some(_) => "approx".to_owned(),
        None => "refused".to_owned(),
    };
    Row { key, exact, volume, class, sharp: figures.sharp, rolled: figures.rolled, words: words.replace(['\t', '\n'], " ") }
}

/// `main`'s table (`d15961ed`), one line a row.
fn main_rows() -> std::collections::HashMap<String, Row> {
    include_str!("shell_corners/main.tsv").lines().skip(1).map(Row::parse).map(|r| (r.key.clone(), r)).collect()
}

/// The rows still built with the rolled corner (N-702, ruled 4): the mitred offset is refused or
/// its body fails a check, and the rolling offset answers as on `main`. The neck at walls of 1
/// and more: the walls close the passage, and the mitred offset cannot drop the closed region
/// (a kernel repair of its own, `shellneck1`).
const NECK_ROLLED: &[&str] = &[
    "NF-1-0", "NF-1-1", "NF-1-2", "NF-2-1", "NF-2-2", "NH-1-1", "NH-1-2", "NH-2-1", "NH-2-2", "NH-4.9-1", "NH-4.9-2",
    "NJ-1-1", "NJ-1-2", "NJ-2-1", "NR-1-0", "NR-1-1", "NR-1-2", "NR-2-1", "NR-2-2", "NR-4.9-0", "NR-4.9-1", "NR-4.9-2",
    "NE-1-0", "NE-1-1", "NE-1-2", "NE-2-1", "NE-2-2", "NE-4.9-0", "NE-4.9-1", "NE-4.9-2",
];

/// The same, on the rounded end of the five other stocks: the mitred body fails a check of the
/// Shell (the measurement: it crosses, or a face's offset is not verified).
const END_ROLLED: &[&str] = &[
    "LE-1-0", "LE-1-1", "LE-2-0", "LE-2-1", "UE-0.5-0", "UE-0.5-1", "UE-1-0", "UE-1-1", "UE-2-0", "UE-2-1",
    "TE-1-0", "TE-1-1", "TE-2-0", "TE-2-1", "SE-0.5-0", "SE-0.5-1", "SE-1-0", "SE-1-1", "SE-2-0", "SE-2-1",
    "XE-1-0", "XE-1-1", "XE-2-0", "XE-2-1",
];

fn rolled_because(key: &str) -> Option<&'static str> {
    if NECK_ROLLED.contains(&key) {
        Some("the neck, closed by the walls")
    } else if END_ROLLED.contains(&key) {
        Some("a rounded end, whose mitred body fails a check")
    } else {
        None
    }
}

/// The rows built from triangles or refused today, as on `main` (the same volume, the same
/// words): all on the neck the walls close.
const NOT_EXACT: &[&str] = &[
    "N_-1-0", "N_-1-1", "N_-1-2", "N_-2-0", "N_-2-1", "N_-2-2", "N_-4.9-0", "N_-4.9-1", "N_-4.9-2",
    "NF-2-0", "NF-4.9-0", "NF-4.9-1", "NF-4.9-2", "NH-1-0", "NH-2-0", "NH-4.9-0",
    "NJ-1-0", "NJ-2-0", "NJ-2-2", "NJ-4.9-0", "NJ-4.9-1", "NJ-4.9-2", "NR-2-0", "NE-2-0",
];

/// Whether the ruling makes this row's corner sharp: a stock of the five, a Hole or an outer
/// Fillet, a wall of 0.5, 1 or 2 (by the measurement, all of them build with the mitre).
fn ruled_sharp(stock: char, feature: char, t: f64) -> bool {
    stock != 'N' && "FHJR".contains(feature) && t <= 2.
}

fn table(stock: char) {
    let mut engine = LastAllowance::new();
    let mut rows = Vec::new();
    for feature in FEATURES {
        for t in WALLS {
            for open in OPEN {
                rows.push((feature, t, build(&mut engine, stock, feature, t, open)));
            }
        }
    }
    if let Some(folder) = std::env::var_os("SHELL_CORNERS_RECORD") {
        let text: String = rows.iter().map(|(_, _, r)| r.line() + "\n").collect();
        std::fs::write(std::path::Path::new(&folder).join(format!("{stock}.tsv")), text).unwrap();
        return;
    }
    let main = main_rows();
    let mut failures = Vec::new();
    let mut gained = Vec::new();
    for (feature, t, row) in &rows {
        let before = &main[&row.key];
        let rolled = rolled_because(&row.key);
        let not_exact = NOT_EXACT.contains(&row.key.as_str());
        let mut fail = |why: String| failures.push(format!("{}: {why} (today {}; main {})", row.key, row.line(), before.line()));
        // The hand figures are the same on both sides.
        if (before.sharp - row.sharp).abs() > 1e-6 || (before.rolled - row.rolled).abs() > 1e-6 {
            fail("the hand figures differ from main's table".into());
        }
        // 1. Nothing exact on main is lost.
        if before.exact && !row.exact {
            fail("exact on main and not today".into());
        }
        if !before.exact && row.exact {
            gained.push(row.key.clone());
        }
        // 2. The corners the ruling makes sharp.
        if ruled_sharp(stock, *feature, *t) && !(row.exact && row.class.starts_with('S')) {
            fail("ruled sharp, and not exact with the sharp figure".into());
        }
        // 3. The rows still rolled are those named; every other exact row is sharp.
        // A row still rolled is the rolling offset's answer, as on main: the same body. So is
        // a row built from triangles or refused: the same volume and the same words.
        let same_as_main = before.exact == row.exact && before.class == row.class && before.words == row.words
            && match (before.volume, row.volume) {
                (Some(a), Some(b)) => (a - b).abs() <= 1e-9,
                (None, None) => true,
                _ => false,
            };
        match (rolled, not_exact) {
            (Some(why), _) if !(row.exact && row.class == "R" && same_as_main) => fail(format!("named rolled ({why}), and not main's exact rolled body")),
            (None, true) if !same_as_main => fail("named not exact, and not built as on main".into()),
            (None, false) if !(row.exact && row.class.starts_with('S')) => fail("not exact with the sharp figure".into()),
            _ => {}
        }
        // A flat stock is shelled as on main: the same body.
        if *feature == '_' && (before.exact != row.exact || before.class != row.class || before.volume.zip(row.volume).is_some_and(|(a, b)| (a - b).abs() > 1e-6)) {
            fail("a flat stock built otherwise than on main".into());
        }
    }
    eprintln!("{stock}: {} rows; not exact on main and exact today: {gained:?}", rows.len());
    let red: std::collections::BTreeSet<&str> = failures.iter().filter_map(|f| f.split(':').next()).collect();
    assert!(failures.is_empty(), "{} of {} rows red ({} findings):\n{}", red.len(), rows.len(), failures.len(), failures.join("\n"));
}

#[test]
fn l_corners() {
    table('L');
}

#[test]
fn u_corners() {
    table('U');
}

#[test]
fn t_corners() {
    table('T');
}

#[test]
fn stepped_corners() {
    table('S');
}

#[test]
fn cross_corners() {
    table('X');
}

#[test]
fn neck_corners() {
    table('N');
}

/// The hand figures against figures worked by hand once: the L with a far Hole, a 2 mm Shell
/// open at the top (5026.779 sharp, 5019.911 rolled, the measurement's report), and the drilled
/// neck (4296.002 rolled: the app's `step_writes_the_drilled_neck_shell_exact` works it out).
#[test]
fn hand_figures_hold_worked_examples() {
    use std::f64::consts::PI;
    let l = hand::figures('L', &outline('L'), 'F', 2., 1, hole_at('L', 'F', 2.));
    // section 1200 - 160 t + 4 t² less the bore's wall (radius 3, clear of every wall) and the
    // bore; 8 deep
    let sharp = 10. * (1200. - PI) - 8. * (1200. - 320. + 16. - 9. * PI);
    assert!((l.sharp - sharp).abs() < 1e-9, "{} {sharp}", l.sharp);
    assert!((l.rolled - (sharp - 8. * (4. - PI))).abs() < 1e-9, "{}", l.rolled);
    assert_eq!(format!("{:.3} {:.3}", l.sharp, l.rolled), "5026.779 5019.911");
    let n = hand::figures('N', &outline('N'), 'F', 2., 1, hole_at('N', 'F', 2.));
    let mouth = 4. - 3f64.sqrt() - 2. * PI / 3.;
    let rolled = 10. * (820. - PI) - 8. * (2. * 256. - 9. * PI + 2. * mouth);
    assert!((n.rolled - rolled).abs() < 1e-9, "{} {rolled}", n.rolled);
    assert_eq!(format!("{:.3}", n.rolled), "4296.002");
}
