//! N-412. Read the three actual Properties strings. A third, interpolated section
//! keeps the Loft on triangles without changing the requested part.
use super::BodyMeasures;
use crate::State;
use solid_engine::{shown_step, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Segment};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Plane3, Shape, ShapeKind};
use std::{collections::HashSet, f64::consts::PI, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Stock,
    Fillet,
    Chamfer,
    Shell,
    Hole,
    Cut,
    Pattern,
    Mirror,
    Pair,
    Trio,
    Bottom,
    Side,
    Square,
    Union,
}
use Op::*;
const PLAIN: [Op; 5] = [Stock, Hole, Cut, Pattern, Mirror];

#[derive(Clone, Copy)]
struct Part {
    round: bool,
    k: f64,
}

impl Part {
    fn make(self, op: Op, middle: bool, carry: bool, sweep: bool, wall: f64) -> (Document, ItemId) {
        let Self { round, k } = self;
        let mut d = Document::new();
        let mut ids = vec![];
        for (y, r) in [(0., 8.), (20., 11.5), (40., 15.)] {
            if y == 20. && !middle || sweep && y != 0. {
                continue;
            }
            let r = if op == Square { 8. } else { r } * k;
            let id = d.add_sketch_placed(Plane::Xz, [0., y * k, 0.], [0.; 3]).unwrap();
            d.sketch_add(
                id,
                if round {
                    Outline::Circle {
                        center: [0.; 2],
                        radius: r,
                    }
                } else {
                    Outline::Rect {
                        center: [0.; 2],
                        size: [2. * r, r],
                    }
                },
            )
            .unwrap();
            ids.push(id);
        }
        let mut id = if sweep {
            let path = d.add_sketch(Plane::Xy);
            d.sketch_add_path(path, [0.; 2], &[Segment::Line { to: [0., 40. * k] }], &[])
                .unwrap();
            d.sweep(ids[0], path).unwrap()
        } else {
            d.loft(&ids).unwrap()
        };
        let point = |x, y, z| [x * k, y * k, z * k];
        let top = |x, z| FacePick {
            point: point(x, 40., z),
            normal: [0., 1., 0.],
        };
        if carry || matches!(op, Fillet | Pair | Trio) {
            id = d
                .fillet(id, 2. * k, vec![point(0., 0., if round { 8. } else { 4. })])
                .unwrap();
        }
        if matches!(op, Chamfer | Pair | Trio | Side | Bottom | Square) {
            let p = match op {
                Side => point(11.5, 20., 5.75),
                Pair | Trio if !round => point(11.5, 20., 5.75),
                Bottom => point(0., 0., 4.),
                Square => point(0., 40., 4.),
                _ => point(0., 40., if round { 15. } else { 7.5 }),
            };
            id = d.chamfer(id, k, vec![p]).unwrap();
        }
        id = match op {
            Shell => d.shell(id, wall * k, Some(top(3., 2.))).unwrap(),
            Hole | Trio => d.hole(id, 5. * k, None, top(0., 0.)).unwrap(),
            Cut | Union => {
                let tool = d.add(ShapeKind::Box);
                d.set_shape(
                    tool,
                    Shape::Box {
                        width: 4. * k,
                        height: 50. * k,
                        depth: 4. * k,
                    },
                );
                d.set_position(tool, point(0., 20., 0.));
                d.combine(
                    if op == Cut {
                        CombineMode::Cut
                    } else {
                        CombineMode::Union
                    },
                    &[id, tool],
                )
                .unwrap()
            }
            Pattern => {
                let row = d
                    .pattern(
                        id,
                        PatternKind::Linear {
                            axis: Axis::X,
                            spacing: 40. * k,
                            count: 3,
                        },
                    )
                    .unwrap();
                d.set_whole_body(row, true);
                row
            }
            Mirror => d.mirror_with_mode(id, Plane3::Yz, 20. * k, true, true).unwrap(),
            _ => id,
        };
        (d, id)
    }

    // Stage 1 independent sums. Fillet losses sum 50,000 arc chords times
    // width 16+0.35y (round: 2πr) at each triangle centroid. Chamfer losses
    // cut setback d = 1 along each adjacent face (N-412, N-445, N-609):
    //   round top (r=15, α=π/2-atan(7/40)): π dy/3 ((15²+15 r_w+r_w²)-(14²+14 r_w+r_w²)),
    //     dy = cos(atan(7/40)), r_w = 15 - (7/40) dy -> 45.209131677435
    //   flat top (+Z, α=π/2-atan(7/80)): sin(α)/2 * (30 - 0.35 sin(α)/3) = 14.885015650280
    fn volume(self, op: Op, twin: f64) -> f64 {
        let (stock, fillet, chamfer) = if self.round {
            (40. * PI * (64. + 120. + 225.) / 3., 27.356407191269, 45.209131677435)
        } else {
            (40. * (128. + 240. + 450.) / 3., 11.270367088656, 14.885015650280)
        };
        let v = match op {
            Stock => stock,
            Fillet => stock - fillet,
            Chamfer => stock - chamfer,
            Hole => stock - 250. * PI,
            Cut => stock - 640.,
            Pattern => 3. * stock,
            Mirror => 2. * stock,
            Pair | Trio if self.round => stock - fillet - chamfer - if op == Trio { 250. * PI } else { 0. },
            Shell if self.round => 5587.621952092139, // R - 38π(a²+ab+b²)/3, a=6.31960595, b=12.96960595
            Shell => 5012.0946917035,                 // F - 38(S(2)+4S(21)+S(40))/6, see flat_shell
            Bottom => 10898.639226814536,             // F - sin(α)(16+0.35 cos(atan(7/80))/3)/2, d=1
            Side => 10886.289750017848,               // F - 40 hypot(1,7/40,7/80) sin(α)/2, d=1
            Square => 5112.,                          // 16*8*40 - 16/2 (90 deg, unchanged)
            _ => return twin,                         // interacting cuts, including the off-centre B hole
        };
        v * self.k.powi(3)
    }
}

const VARYING_ANGLE_REFUSAL: &str =
    "The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.";

fn exact(d: &Document, id: ItemId) -> Arc<Mesh> {
    let budget = Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap());
    let m = MeshEngine::new()
        .build_within(&d.tagged_solid_of(id).unwrap(), budget)
        .unwrap();
    assert!(m.exact, "{:?}", m.approximation_reason());
    m
}

// On the flat Loft with a bottom +Z Fillet (R = 2), the side Chamfer pick expands
// to a 3-edge tangent chain whose middle arc (where the Fillet cylinder meets the
// tilted +X wall) swings in dihedral angle by 9.065 deg (90.861 to 99.926 deg).
// Exact Chamfer refuses it in plain words (N-465, N-477, N-609), and the run is cut in
// triangles on the kernel's own triangles of the filleted Loft (N-630).
fn exact_refused(d: &Document, id: ItemId) -> Arc<Mesh> {
    let budget = Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap());
    let m = MeshEngine::new()
        .build_within(&d.tagged_solid_of(id).unwrap(), budget)
        .unwrap();
    assert!(!m.exact, "expected exact chamfer refusal, got exact volume {}", m.volume);
    assert_eq!(m.approximation_reason(), Some(VARYING_ANGLE_REFUSAL));
    m
}

// The triangle route alone (`MeshEngine::mesh_only`, and the window on a Loft the kernel
// does not build, such as one of three sections) cuts the picked side edge's bevel plane
// alone, carried down until it runs out on the Fillet, and leaves the tangent chain's other
// two edges (the Fillet arc and the bottom +X edge) sharp: its Fillet on the leaning +X wall
// ends in the plane x = 8 of the bottom +X edge, so there is no run round the arc to follow.
// `main` builds these the same way. Where the kernel builds the stock, the window cuts the
// whole run on the kernel's triangles instead (`assert_run_cut`, N-630).
fn assert_triangle_route_leaves_bottom_plus_x_edge(name: &str, m: &Mesh, k: f64) {
    let tol = 1e-3 * k;
    let bottom_x = 8. * k;
    let mut max_x = f64::NEG_INFINITY;
    let mut has_back_corner = false;
    let mut has_fillet_end = false;
    let mut setback_vertices = 0_usize;
    for &[x, y, z] in &m.positions {
        let (x, y, z) = (x as f64, y as f64, z as f64);
        if y.abs() <= tol {
            if x > max_x {
                max_x = x;
            }
            if (x - bottom_x).abs() <= tol {
                if (z + 4. * k).abs() <= tol {
                    has_back_corner = true;
                }
                if z > 2.0 * k && z < 2.3 * k {
                    has_fillet_end = true;
                }
            } else if x > 6.5 * k && x < bottom_x - tol && z > -4. * k + tol && z < 2.1 * k {
                setback_vertices += 1;
            }
        }
    }
    assert!(
        (max_x - bottom_x).abs() <= tol && has_back_corner && has_fillet_end && setback_vertices == 0,
        "{name}: expected the triangle route to leave the bottom +X edge at x = {bottom_x} (max_x = {max_x}, back_corner = {has_back_corner}, fillet_end = {has_fillet_end}, setback_vertices = {setback_vertices}); update flat_pair_trio_picked_edge_only_hand and the CHANGELOG with it"
    );
}

fn reference(m: &Mesh, v: f64) -> [f64; 9] {
    let [l, h] = m.exact_bounds.unwrap();
    [
        h[0] - l[0],
        h[1] - l[1],
        h[2] - l[2],
        v,
        v / 1000.,
        m.area,
        m.centre[0],
        m.centre[1],
        m.centre[2],
    ]
}

fn read(d: Document, id: ItemId, m: Arc<Mesh>) -> [String; 3] {
    let mut s = State::default();
    s.doc = d;
    if s.doc.parent_of(id).is_some() {
        s.nested_measures
            .insert(id, BodyMeasures::from_mesh(&m, s.doc.sketch_miss(id)));
    } else {
        s.accept_body(id, Ok(m));
    }
    let item = s.doc.item(id).unwrap();
    [
        s.shown_measures(item).unwrap().size_and_volume(),
        s.body_mass(item).unwrap_or_default(),
        s.mass_note(item).unwrap_or_default(),
    ]
}

// Use the writer's step even where show_number drops zeros (87000 to
// units, or to thousands?). Size used to be written directly to .001.
fn check(name: &str, d: Document, id: ItemId, m: Arc<Mesh>, truth: [f64; 9], bad: &mut Vec<String>) {
    assert!(!m.exact);
    let miss = d.sketch_miss(id);
    let v = m.shown_volume(miss);
    let a = m.shown_area(miss);
    let c = m.shown_centre(miss).1;
    // The panel must also carry the cut through a hole, even if that hole
    // already made the readout coarse enough to pass the comparison.
    if name.starts_with("carry") {
        let p = Part {
            round: name.starts_with("carryR"),
            k: 1.,
        };
        let build = |op| {
            let (part, root) = p.make(op, true, false, false, 2.);
            MeshEngine::mesh_only()
                .build(&part.tagged_solid_of(root).unwrap())
                .unwrap()
        };
        let base = build(Stock);
        let fillet = build(Fillet);
        let copies = if name.ends_with("Pattern") {
            3.
        } else if name.ends_with("Mirror") {
            2.
        } else {
            1.
        };
        let loss = (base.volume - fillet.volume).abs() * copies;
        if v.error + 1e-8 < loss {
            bad.push(format!("{name} carry V {} < {loss}", v.error));
        }
        // Net change in area is a lower bound on the replaced strips for these convex cuts.
        let strips = (base.area - fillet.area).abs() * copies;
        if a.error + 1e-8 < strips {
            bad.push(format!("{name} carry A {} < {strips}", a.error));
        }
    }
    let size = m.shown_size(miss);
    let lines = read(d, id, m);
    println!("CASE {name} {}", lines.join(" | "));
    let mut readings = lines.clone();
    // N-425. A missing coordinate must be the one whose step spans
    // that axis. Keep the three slots aligned for the numerical checks.
    let hidden = size.map(|side| shown_step(c) >= side.value);
    if name != "R2Shell" {
        if hidden == [true; 3] {
            if !lines[2].contains("centre unavailable") {
                bad.push(format!("{name} centre should be unavailable: {}",lines[2]));
            } else {
                readings[2] = lines[2].replace("centre unavailable", "centre (NaN, NaN, NaN)");
            }
        } else {
            readings[2] = lines[2].replace("—", "NaN");
        }
    }
    let numbers: Vec<f64> = readings
        .iter()
        .flat_map(|l| l.split([' ', '(', ')', ',']))
        .filter_map(|s| s.parse().ok())
        .collect();
    let steps = [
        shown_step(size[0].error),
        shown_step(size[1].error),
        shown_step(size[2].error),
        shown_step(v.error),
        shown_step(v.error / 1000.),
        shown_step(a.error),
        shown_step(c),
        shown_step(c),
        shown_step(c),
    ];
    let labels = ["X", "Y", "Z", "V", "M", "A", "Cx", "Cy", "Cz"];
    // Only R2's open round shell has no significant volume at the measured spread.
    let unavailable = name == "R2Shell" && lines[0].ends_with("volume unavailable");
    let mut numbers = numbers;
    if unavailable {
        assert!(lines[1].is_empty());
        if numbers.len() == 3 {
            bad.push(format!("{name} missing area"));
        }
        if numbers.len() == 4 {
            numbers.splice(3..3, [0., 0.]);
        }
        assert!(matches!(numbers.len(), 3 | 6), "{lines:?}");
    } else {
        assert_eq!(numbers.len(), 9, "{name} {lines:?}");
    }
    if numbers[..3].iter().any(|&x| x <= 0.) {
        bad.push(format!("{name} nonpositive width"));
    }
    if name == "R2Stock" && !lines[0].starts_with("about 60 x 80 x 60 mm,") {
        bad.push(format!("{name} bare size"));
    }

    for (i, n) in numbers.into_iter().enumerate() {
        if unavailable && (i == 3 || i == 4) {
            continue;
        }
        if i >= 6 && hidden[i-6] {
            if !n.is_nan() && hidden != [true; 3] {bad.push(format!("{name} {} must be withheld", labels[i]));}
            continue;
        }
        if !n.is_finite() || (n - truth[i]).abs() > steps[i] + 1e-8 {
            bad.push(format!("{name} {} {n} vs {} step {}", labels[i], truth[i], steps[i]));
        }
    }
}

fn closed(m: &Mesh) -> bool {
    let mut uses = HashSet::new();
    for (_, tri) in m.face_triangles() {
        let t = tri.map(|p| p.map(|x| (x * 1e8).round() as i64));
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            if a == b || !uses.insert((a, b)) {
                return false;
            }
        }
    }
    m.volume > 0. && uses.iter().all(|&(a, b)| uses.contains(&(b, a)))
}

fn verify(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} bad cells\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn interpolated_lofts_and_exact_twins() {
    let mut bad = vec![];
    for round in [false, true] {
        for k in [1., 2.] {
            let p = Part { round, k };
            for op in [
                Stock, Fillet, Chamfer, Shell, Hole, Cut, Pattern, Mirror, Pair, Trio, Side, Bottom, Square,
            ] {
                if matches!(op, Side | Bottom | Square) && (round || k == 2.) {
                    continue;
                }
                let name = format!("{}{k}{op:?}", if round { "R" } else { "F" });
                let (d, id) = p.make(op, false, false, false, 2.);
                let truth = if !round && matches!(op, Pair | Trio) {
                    let fallback = exact_refused(&d, id);
                    // The side pick's whole tangent run cut at Size along each face, on the
                    // kernel's triangles (N-630).
                    assert_run_cut(&format!("{name}Fallback"), &fallback, k);
                    let hand = flat_pair_trio_whole_run_hand((op == Trio).then_some([0., 0.]), k);
                    check(&format!("{name}Fallback"), d, id, fallback, hand, &mut bad);
                    // The three-section Loft below is built in triangles alone.
                    flat_pair_trio_picked_edge_only_hand((op == Trio).then_some([0., 0.]), k, true)
                } else {
                    let twin = exact(&d, id);
                    let expected = p.volume(op, twin.volume);
                    let tol = 1e-4 * k.powi(3);
                    assert!(
                        (twin.volume - expected).abs() <= tol,
                        "{name} exact twin {:.9} vs {expected:.9} (tol {tol})",
                        twin.volume
                    );
                    if !round && k == 1. {
                        let step = shown_step(twin.shown_volume(d.sketch_miss(id)).error);
                        let [line, mass, note] = read(d, id, twin.clone());
                        println!("TWIN {op:?} {line} | {mass} | {note}");
                        let shown: f64 = line.split_once("volume ").unwrap().1.split_whitespace().next().unwrap().parse().unwrap();
                        assert!((shown-expected).abs() <= step, "{op:?} {line} vs {expected}");
                        assert!(mass.starts_with("Mass ") && note.starts_with("area ") && note.contains("centre ("));
                    }
                    reference(&twin, expected)
                };
                let (d, id) = p.make(op, true, false, false, 2.);
                let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
                if !round && matches!(op, Pair | Trio) {
                    assert_triangle_route_leaves_bottom_plus_x_edge(&name, &m, k);
                }
                if op == Shell && !closed(&m) {
                    bad.push(format!("{name} open"));
                }
                check(&name, d, id, m, truth, &mut bad);
            }
        }
    }
    verify(bad);
}

/// The run's removal is the figure `crates/model/tests/chamfer_runs.rs` works out its own
/// way for the same Loft (its `Loft` with the Fillet on the bottom edge), at both its sizes.
#[test]
fn whole_run_removal_matches_the_chamfer_runs_table() {
    for (d, figure) in [(1., 23.720488), (1.8, 76.216004)] {
        let (removed, _, _) = flat_run_removed(d);
        assert!((removed - figure).abs() < 1e-5, "{d}: {removed} vs {figure}");
    }
}

#[test]
fn review_bq_saved_files() {
    let mut bad = vec![];
    for (op, file, id) in [
        (Chamfer, "chamfer-large", 5),
        (Side, "chamfer-side", 5),
        (Fillet, "fillet-small", 5),
        (Pair, "together", 6),
        (Trio, "together", 7),
        (Shell, "shell", 5),
    ] {
        let path = format!(
            "{}/../docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-{file}.solid.unchecked",
            env!("CARGO_MANIFEST_DIR")
        );
        let json = std::fs::read_to_string(path).unwrap();
        let d = Document::from_json(&json).unwrap();
        let p = Part { round: false, k: 1. };
        let name = format!("B{op:?}");
        let truth = if matches!(op, Pair | Trio) {
            let fallback = exact_refused(&d, id);
            // The side pick's whole tangent run cut at Size along each face, on the
            // kernel's triangles (N-630).
            assert_run_cut(&format!("{name}Fallback"), &fallback, 1.);
            let hand = flat_pair_trio_whole_run_hand((op == Trio).then_some([3., 3.]), 1.);
            check(
                &format!("{name}Fallback"),
                Document::from_json(&json).unwrap(),
                id,
                fallback,
                hand,
                &mut bad,
            );
            // Built below by the triangle route alone (`MeshEngine::mesh_only`).
            flat_pair_trio_picked_edge_only_hand((op == Trio).then_some([3., 3.]), 1., true)
        } else {
            let twin = exact(&d, id);
            let expected = p.volume(op, twin.volume);
            let tol = 1e-4;
            assert!(
                (twin.volume - expected).abs() <= tol,
                "{name} exact twin {:.9} vs {expected:.9} (tol {tol})",
                twin.volume
            );
            reference(&twin, expected)
        };
        let built = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap());
        if op == Shell {
            let stock = MeshEngine::mesh_only().build(&d.tagged_solid_of(4).unwrap()).unwrap();
            assert_eq!(stock.indices.len() / 3, 16);
            match &built {
                Err(e) => {
                    assert!(
                        e.message.contains("close") && e.message.contains("thickness"),
                        "{}",
                        e.message
                    );
                    continue;
                }
                Ok(_) => bad.push("BShell accepted open result".into()),
            }
        }
        let built = built.unwrap();
        if matches!(op, Pair | Trio) {
            assert_triangle_route_leaves_bottom_plus_x_edge(&name, &built, 1.);
        }
        check(&name, d, id, built, truth, &mut bad);
    }
    verify(bad);
}

#[test]
fn carried_by_each_operation() {
    let mut bad = vec![];
    for round in [false, true] {
        let p = Part { round, k: 1. };
        for op in [Pattern, Mirror, Cut, Hole, Union, Chamfer] {
            let name = format!("carry{}{op:?}", if round { "R" } else { "F" });
            let (d, id) = p.make(op, false, true, false, 2.);
            let twin = exact(&d, id);
            let (d, id) = p.make(op, true, true, false, 2.);
            let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
            check(&name, d, id, m, reference(&twin, twin.volume), &mut bad);
        }
    }
    verify(bad);
}

#[test]
fn original_readings_without_finishes() {
    let baseline = [
        "about 137000 mm3|Mass about 137 g|about 15400 mm2, centre (0, 48, 0) (approximate)",
        "about 131000 mm3|Mass about 131 g|about 17700 mm2, centre (0, 48, 0) (approximate)",
        "about 132000 mm3|Mass about 132 g|about 17800 mm2, centre (0, 48, 0) (approximate)",
        "about 411000 mm3|Mass about 411 g|about 46100 mm2, centre (80, 48, 0) (approximate)",
        "about 274000 mm3|Mass about 274 g|about 30700 mm2, centre (40, 48, 0) (approximate)",
        "about 64340 mm3|Mass about 64.34 g|about 9700 mm2, centre (0, 40, 0) (approximate)",
        "about 58100 mm3|Mass about 58.1 g|about 12000 mm2, centre (0, 40, 0) (approximate)",
        "about 59220 mm3|Mass about 59.22 g|about 12100 mm2, centre (0, 40, 0) (approximate)",
        "about 193000 mm3|Mass about 193 g|about 29000 mm2, centre (80, 40, 0) (approximate)",
        "about 128700 mm3|Mass about 128.7 g|about 19300 mm2, centre (40, 40, 0) (approximate)",
    ];
    let mut expected = baseline.iter();
    for sweep in [false, true] {
        for op in PLAIN {
            let (d, id) = Part { round: true, k: 2. }.make(op, true, false, sweep, 2.);
            let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
            let [line, mass, note] = read(d, id, m);
            assert_eq!(
                format!("{}|{mass}|{note}", line.split_once(", ").unwrap().1),
                *expected.next().unwrap(),
                "{sweep} {op:?}"
            );
        }
    }
}

// Independent Simpson quadrature for the flat Loft with bottom +Z Fillet (R = 2) and
// optional through-Hole (diameter 5 at `[cx, cz]`), with or without the side +X/+Z
// Chamfer (d = 1 along each wall) as the triangle route builds it on its own triangles
// (`MeshEngine::mesh_only`, and the window on a Loft the kernel does not build): the picked
// side edge's bevel plane alone, carried down until it runs out on the Fillet, with the
// tangent chain's other two edges (the Fillet arc and the bottom +X edge) left sharp. The
// triangle route's Fillet on a leaning wall ends in the plane x = 8 of the bottom +X edge,
// so the run round its arc is not there to follow (also on `main`). The hole stays clear of
// the ±X walls and the side bevel; only the +Z wall / bottom Fillet clips the off-centre
// hole. Parameterizing the Fillet by arc angle φ avoids the vertical-slope singularity at
// y = 0.
fn flat_pair_trio_picked_edge_only_hand(hole: Option<[f64; 2]>, k: f64, side_bevel: bool) -> [f64; 9] {
    let (a, b) = (7_f64 / 40., 3.5_f64 / 40.);
    let (u, w) = (a.hypot(1.), b.hypot(1.));
    let r = 2_f64;
    let yc = r;
    let zc = 4. + b * yc - r * w;
    let phi_max = PI / 2. - b.atan();
    let y_tan = yc - r * phi_max.cos();
    let sin_as = if side_bevel { (1. - ((a * b) / (u * w)).powi(2)).sqrt() } else { 0. };
    let bevel_factor = (w * w + (a * w + b * u).powi(2) + u * u).sqrt() / u.hypot(w);
    let phi_ch = (1. - sin_as / r).asin() - b.atan();
    let y_exit = (5.5 - 4.) / b;

    let disk = |zmax: f64| -> (f64, f64, f64, f64, f64) {
        let Some([cx, cz]) = hole else { return (0., 0., 0., 0., 0.) };
        let hr = 2.5_f64;
        if zmax >= cz + hr {
            let area = PI * hr * hr;
            return (area, area * cx, area * cz, 2. * PI * hr, 0.);
        }
        if zmax <= cz - hr {
            return (0., 0., 0., 0., 0.);
        }
        let phi = ((zmax - cz) / hr).clamp(-1., 1.).acos();
        let (s, c) = (phi.sin(), phi.cos());
        let above = hr * hr * (phi - s * c);
        let zm_above = (2. / 3.) * hr.powi(3) * s.powi(3);
        let area = PI * hr * hr - above;
        (area, area * cx, area * cz - zm_above, 2. * hr * (PI - phi), 2. * hr * s)
    };

    let (mut v, mut mx, mut my, mut mz, mut a_lat) = (0., 0., 0., 0., 0.);
    let n = 400_usize;
    for (p0, p1) in [(0., phi_ch), (phi_ch, phi_max)] {
        let dp = (p1 - p0) / n as f64;
        for i in 0..=n {
            let phi = p0 + i as f64 * dp;
            let wt = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. } * (dp / 3.);
            let y = yc - r * phi.cos();
            let dy = r * phi.sin();
            let zf = zc + r * phi.sin();
            let (x, z) = (8. + a * y, 4. + b * y);
            let rem = (sin_as - (z - zf) / w).max(0.);
            let (px, pz) = (u * rem, w * rem);
            let a_rect = (2. * x) * (zf + z);
            let iz_rect = a_rect * 0.5 * (zf - z);
            let a_ch = 0.5 * px * pz;
            let (ix_ch, iz_ch) = (a_ch * (x - px / 3.), a_ch * (zf - pz / 3.));
            let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(zf);
            let area = a_rect - a_ch - a_h;
            v += wt * area * dy;
            mx += wt * (-ix_ch - ix_h) * dy;
            my += wt * (y * area) * dy;
            mz += wt * (iz_rect - iz_ch - iz_h) * dy;
            a_lat += wt
                * ((((zf + z) * u + (zf + z - pz) * u + (2. * x) * w + px.hypot(pz) * bevel_factor + arc_h) * dy)
                    + (2. * x - px - chord_h) * r);
        }
    }
    for (y0, y1) in [(y_tan, y_exit), (y_exit, 40.)] {
        let h = (y1 - y0) / n as f64;
        for i in 0..=n {
            let y = y0 + i as f64 * h;
            let wt = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. } * (h / 3.);
            let (x, z) = (8. + a * y, 4. + b * y);
            let (px, pz) = (u * sin_as, w * sin_as);
            let a_rect = 4. * x * z;
            let a_ch = 0.5 * px * pz;
            let (ix_ch, iz_ch) = (a_ch * (x - px / 3.), a_ch * (z - pz / 3.));
            let (a_h, ix_h, iz_h, arc_h, chord_h) = disk(z);
            let area = a_rect - a_ch - a_h;
            v += wt * area;
            mx += wt * (-ix_ch - ix_h);
            my += wt * (y * area);
            mz += wt * (-iz_ch - iz_h);
            a_lat += wt
                * ((2. * z) * u
                    + (2. * z - pz) * u
                    + (2. * x) * w
                    + (2. * x - px - chord_h) * w
                    + px.hypot(pz) * bevel_factor
                    + arc_h);
        }
    }
    let cap = |y: f64, zf: f64| {
        let (x, z) = (8. + a * y, 4. + b * y);
        let rem = (sin_as - (z - zf) / w).max(0.);
        (2. * x) * (zf + z) - 0.5 * u * w * rem * rem - disk(zf).0
    };
    let area = a_lat + cap(0., zc) + cap(40., 7.5);
    let vk = v * k.powi(3);
    [30. * k, 40. * k, 15. * k, vk, vk / 1000., area * k * k, mx / v * k, my / v * k, mz / v * k]
}

type V3 = [f64; 3];
fn add3(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub3(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul3(a: V3, s: f64) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot3(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross3(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit3(a: V3) -> V3 { mul3(a, 1. / dot3(a, a).sqrt()) }

/// The run the side Chamfer runs on in the window (decision N-630): its pick expands to the
/// tangent chain on the +X wall (x = 8 + 7y/40), the side +X/+Z edge, the bottom Fillet's
/// arc and the bottom +X edge, in that order from the top. Each piece: its point at a
/// parameter in [0, 1] and the normal of the face across the bevel from the +X wall.
fn flat_run() -> Vec<Box<dyn Fn(f64) -> (V3, V3)>> {
    let (a, b, r) = (7_f64 / 40., 3.5_f64 / 40., 2_f64);
    let zc = 4. + b * r - r * b.hypot(1.);
    let top_phi = 1f64.atan2(b);
    let arc = move |t: f64| {
        let phi = top_phi * (1. - t);
        let y = r - r * phi.cos();
        ([8. + a * y, y, zc + r * phi.sin()], [0., -phi.cos(), phi.sin()])
    };
    let tangent = arc(0.).0;
    let (top, n_z) = ([15., 40., 7.5], unit3([0., -b, 1.]));
    let (b0, b1) = ([8., 0., zc], [8., 0., -4.]);
    vec![
        Box::new(move |t| (add3(top, mul3(sub3(tangent, top), t)), n_z)),
        Box::new(arc),
        Box::new(move |t| (add3(b0, mul3(sub3(b1, b0), t)), [0., -1., 0.])),
    ]
}

/// What the side Chamfer at Size `d` along each face, cut whole along [`flat_run`], removes
/// from the flat Loft with its bottom Fillet: volume, first moment and the change of area.
/// A section normal to the edge, between the edge and the two rails at `d` along each face
/// (each face taken flat across the bevel, the Fillet by its tangent plane, as the triangle
/// tool cuts it), sweeps dV = A (1 - kappa c . N) ds on the plane curve (kappa N its
/// curvature vector, c the section's centroid from the edge); a strip at offsets u in [0, l]
/// along a face sweeps (1 - kappa (t . N) u) ds. Where the run ends on a face that is not
/// normal to it (the top, y = 40, and the -Z wall, z = -4 - 7y/80) each strip runs on to that
/// face, and the end face loses the bevel's triangle there. Simpson's rule on 400 intervals
/// a piece.
fn flat_run_removed(d: f64) -> (f64, V3, f64) {
    const N: usize = 400;
    let face = unit3([1., -7. / 40., 0.]);
    let run = flat_run();
    let frame = |e: V3, n2: V3| {
        let mut t1 = unit3(cross3(face, e));
        if dot3(t1, n2) > 0. { t1 = mul3(t1, -1.); }
        let mut t2 = unit3(cross3(n2, e));
        if dot3(t2, face) > 0. { t2 = mul3(t2, -1.); }
        (t1, t2)
    };
    let (mut volume, mut moment, mut area) = (0., [0.; 3], 0.);
    for piece in &run {
        let h = 1e-5;
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let w = if i == 0 || i == N { 1. } else if i % 2 == 1 { 4. } else { 2. } / (3. * N as f64);
            let (tm, tp) = ((t - h).max(0.), (t + h).min(1.));
            let (pm, pp, mid) = (piece(tm).0, piece(tp).0, piece((tm + tp) / 2.).0);
            let d1 = mul3(sub3(pp, pm), 1. / (tp - tm));
            let d2 = mul3(add3(sub3(pp, mul3(mid, 2.)), pm), 4. / ((tp - tm) * (tp - tm)));
            let speed = dot3(d1, d1).sqrt();
            let e = mul3(d1, 1. / speed);
            let kappa = mul3(sub3(d2, mul3(e, dot3(d2, e))), 1. / (speed * speed));
            let (p, n2) = piece(t);
            let (t1, t2) = frame(e, n2);
            let section = 0.5 * d * d * dot3(t1, t2).clamp(-1., 1.).acos().sin();
            let c = mul3(add3(t1, t2), d / 3.);
            let dv = w * speed * section * (1. - dot3(kappa, c));
            volume += dv;
            moment = add3(moment, mul3(add3(p, c), dv));
            let width = dot3(sub3(t2, t1), sub3(t2, t1)).sqrt() * d;
            let strip = |t: V3| d * (1. - dot3(kappa, t) * d / 2.);
            area += w * speed * (width * (1. - dot3(kappa, mul3(add3(t1, t2), d / 2.))) - strip(t1) - strip(t2));
        }
    }
    // The two ends: the start of the side edge on the top face, the end of the bottom +X edge
    // on the -Z wall.
    for (end, m) in [(0usize, [0., 1., 0.]), (2, [0., 7. / 80., 1.])] {
        let piece = &run[end];
        let (t0, t1) = if end == 0 { (0., 1e-6) } else { (1. - 1e-6, 1.) };
        let e = unit3(sub3(piece(t1).0, piece(t0).0));
        let (p, n2) = piece(if end == 0 { 0. } else { 1. });
        let (u1, u2) = frame(e, n2);
        let section = 0.5 * d * d * dot3(u1, u2).clamp(-1., 1.).acos().sin();
        let run_to = |c: V3| -dot3(c, m) / dot3(e, m);
        let sign = if end == 0 { -1. } else { 1. };
        let c = mul3(add3(u1, u2), d / 3.);
        let dv = sign * section * run_to(c);
        volume += dv;
        moment = add3(moment, mul3(add3(p, c), dv));
        let width = dot3(sub3(u2, u1), sub3(u2, u1)).sqrt() * d;
        area += sign * (width * run_to(mul3(add3(u1, u2), d / 2.)) - d * run_to(mul3(u1, d / 2.)) - d * run_to(mul3(u2, d / 2.)));
        area -= section / dot3(e, unit3(m)).abs();
    }
    (volume, moment, area)
}

/// The flat Pair/Trio cells as the window builds them: the side Chamfer (d = 1) cut whole
/// along [`flat_run`], at Size along each face, from the Fillet body of
/// [`flat_pair_trio_picked_edge_only_hand`] without its bevel.
fn flat_pair_trio_whole_run_hand(hole: Option<[f64; 2]>, k: f64) -> [f64; 9] {
    let body = flat_pair_trio_picked_edge_only_hand(hole, 1., false);
    let (v, c) = (body[3], [body[6], body[7], body[8]]);
    let (dv, dm, da) = flat_run_removed(1.);
    let left = v - dv;
    let centre: V3 = std::array::from_fn(|i| (c[i] * v - dm[i]) / left);
    let vk = left * k.powi(3);
    [30. * k, 40. * k, 15. * k, vk, vk / 1000., (body[5] + da) * k * k, centre[0] * k, centre[1] * k, centre[2] * k]
}

/// Every edge of [`flat_run`] cut along its length: no point of it (100 along each piece, k
/// scaled, farther than 0.3 Size from the run's two ends) is within 0.1 Size of the body's
/// triangles. It reads the whole run, from y = 0 to the top face at y = 40 k.
fn assert_run_cut(name: &str, m: &Mesh, k: f64) {
    let size = k;
    let triangles: Vec<[V3; 3]> = m.face_triangles().map(|(_, t)| t).collect();
    let (start, end) = (mul3(flat_run()[0](0.).0, k), mul3(flat_run()[2](1.).0, k));
    let far = |a: V3, b: V3| dot3(sub3(a, b), sub3(a, b)).sqrt();
    for (piece, edge) in flat_run().iter().zip(["side +X/+Z", "Fillet arc", "bottom +X"]) {
        let kept: Vec<V3> = (0..=100)
            .map(|i| mul3(piece(i as f64 / 100.).0, k))
            .filter(|p| far(*p, start) >= 0.3 * size && far(*p, end) >= 0.3 * size)
            .filter(|p| triangles.iter().any(|t| point_to_triangle(*p, t) <= 0.1 * size))
            .collect();
        assert!(kept.is_empty(), "{name}: the {edge} edge is not cut along its length, the body still has {} of its points, the first {:?}", kept.len(), kept.first());
    }
}

/// Distance from `p` to the triangle `t` (Ericson, Real-Time Collision Detection 5.1.5).
fn point_to_triangle(p: V3, [a, b, c]: &[V3; 3]) -> f64 {
    let (a, b, c) = (*a, *b, *c);
    let (ab, ac, ap) = (sub3(b, a), sub3(c, a), sub3(p, a));
    let (d1, d2) = (dot3(ab, ap), dot3(ac, ap));
    let q = if d1 <= 0. && d2 <= 0. { a } else {
        let bp = sub3(p, b);
        let (d3, d4) = (dot3(ab, bp), dot3(ac, bp));
        if d3 >= 0. && d4 <= d3 { b } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0. && d1 >= 0. && d3 <= 0. { add3(a, mul3(ab, d1 / (d1 - d3))) } else {
                let cp = sub3(p, c);
                let (d5, d6) = (dot3(ab, cp), dot3(ac, cp));
                if d6 >= 0. && d5 <= d6 { c } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0. && d2 >= 0. && d6 <= 0. { add3(a, mul3(ac, d2 / (d2 - d6))) } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. { add3(b, mul3(sub3(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6)))) } else {
                            let den = 1. / (va + vb + vc);
                            add3(a, add3(mul3(ab, vb * den), mul3(ac, vc * den)))
                        }
                    }
                }
            }
        }
    };
    far3(q, p)
}

fn far3(a: V3, b: V3) -> f64 {
    dot3(sub3(a, b), sub3(a, b)).sqrt()
}

// Exact integration of a quadratic cross-section and its cubic first
// moment. The side trapezoids run along the two sloping wall lengths.
fn flat_shell(t: f64, k: f64) -> [f64; 9] {
    let (a, b) = (7_f64 / 40., 3.5_f64 / 40.);
    let (u, w) = (a.hypot(1.), b.hypot(1.));
    let cavity = |s: f64| {
        let x = |y| 8. + a * y - s * u;
        let z = |y| 4. + b * y - s * w;
        let area = |y| 4. * x(y) * z(y);
        let h = 40. - s;
        let mid = s + h / 2.;
        let v = h * (area(s) + 4. * area(mid) + area(40.)) / 6.;
        let moment = h * (s * area(s) + 4. * mid * area(mid) + 40. * area(40.)) / 6.;
        let sides = 2. * h * ((x(s) + x(40.)) * w + (z(s) + z(40.)) * u);
        (v, moment, sides + area(s), area(40.))
    };
    let (outer, m, a, top) = cavity(0.);
    let (inner, n, b, opening) = cavity(t);
    let v = (outer - inner) * k.powi(3);
    [
        30. * k,
        40. * k,
        15. * k,
        v,
        v / 1000.,
        (a + b + top - opening) * k * k,
        0.,
        (m - n) * k / (outer - inner),
        0.,
    ]
}

#[test]
fn wall_sweep() {
    let mut bad = vec![];
    for k in [1., 2.] {
        let p = Part { round: false, k };
        let (stock, id) = p.make(Stock, true, false, false, 0.);
        let m = MeshEngine::mesh_only()
            .build(&stock.tagged_solid_of(id).unwrap())
            .unwrap();
        assert_eq!(m.indices.len() / 3, 26);
        for j in 2..=31 {
            let t = j as f64 / 10.;
            let name = format!("wall{k}/{j}");
            let (d, id) = p.make(Shell, true, false, false, t);
            match MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()) {
                Ok(m) => {
                    if matches!(j, 11 | 16) { bad.push(format!("{name} expected refusal")); }
                    if !closed(&m) {
                        bad.push(format!("{name} open"));
                    }
                    check(&name, d, id, m, flat_shell(t, k), &mut bad);
                }
                Err(e) => {
                    println!("REFUSED {name} {}", e.message);
                    assert!(
                        e.message.contains("thickness")
                            && (e.message.contains("cavity") || e.message.contains("close")),
                        "{}",
                        e.message
                    );
                    // Only 1.1 and 1.6 (times scale) leave open walls on the 26-triangle stock.
                    if !matches!(j, 11 | 16) || !e.message.contains("close") {
                        bad.push(format!("{name} unexpected refusal: {}", e.message));
                    }
                }
            }
        }
    }
    verify(bad);
}

// A cut can leave a row of new vertices on one chord. Their neighbours
// alone miss the sag. The ring has height 2 sqrt(12²-4²), the torus
// segment is 2 sqrt(15²-12²) across. A nearly collapsed Loft section
// instead made a sliver report an enormous radius and all widths zero.
#[test]
fn size_between_facets_and_on_slivers() {
    for (file, id, truth) in [
        (
            "docs/notes/2026-12-05/review-w-work/parts/ball-bore.solid",
            3,
            [24., 2. * 128_f64.sqrt(), 24.],
        ),
        (
            "docs/notes/2026-12-05/review-w-work/parts/torus-plane-x-12.solid",
            4,
            [3., 6., 18.],
        ),
        ("crates/model/tests/shown-as-tag/loft.solid", 3, [17., 7., 20.]),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(file);
        let d = Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
        let size = m.shown_size(d.sketch_miss(id));
        let [line, _, _] = read(d, id, m);
        for (i, n) in [1, 3, 5].into_iter().enumerate() {
            let x: f64 = line.split_whitespace().nth(n).unwrap().parse().unwrap();
            assert!(
                x > 0. && (x - truth[i]).abs() <= shown_step(size[i].error),
                "{file} {line}"
            );
        }
    }
}

mod digits;

mod walls;
