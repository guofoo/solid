//! Review CU probe (scratch; copied into crates/model/tests for one run, then removed).
use solid_engine::{Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Segment};
use solid_model::{Document, ItemId, Shape, ShapeKind};
use std::{io::Write, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Stock,
    Fillet,
    Chamfer,
    Pair,
    Trio,
    Side,
    Bottom,
    Square,
}
use Op::*;

fn begin(name: &str) {
    println!("BEGIN {name}");
    std::io::stdout().flush().unwrap();
}

fn budget() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}

/// The about.rs Part::make, with an origin offset `o` (decision N-602 probe).
fn make(round: bool, k: f64, op: Op, middle: bool, o: [f64; 3]) -> (Document, ItemId) {
    let mut d = Document::new();
    let mut ids = vec![];
    for (y, r) in [(0., 8.), (20., 11.5), (40., 15.)] {
        if y == 20. && !middle {
            continue;
        }
        let r = if op == Square { 8. } else { r } * k;
        let id = d.add_sketch_placed(Plane::Xz, [o[0], y * k + o[1], o[2]], [0.; 3]).unwrap();
        d.sketch_add(
            id,
            if round {
                Outline::Circle { center: [0.; 2], radius: r }
            } else {
                Outline::Rect { center: [0.; 2], size: [2. * r, r] }
            },
        )
        .unwrap();
        ids.push(id);
    }
    let mut id = d.loft(&ids).unwrap();
    let point = |x: f64, y: f64, z: f64| [x * k + o[0], y * k + o[1], z * k + o[2]];
    let top = |x, z| FacePick { point: point(x, 40., z), normal: [0., 1., 0.] };
    if matches!(op, Fillet | Pair | Trio) {
        id = d.fillet(id, 2. * k, vec![point(0., 0., if round { 8. } else { 4. })]).unwrap();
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
    if op == Trio {
        id = d.hole(id, 5. * k, None, top(0., 0.)).unwrap();
    }
    (d, id)
}

fn show(name: &str, r: Result<Arc<Mesh>, solid_engine::BuildError>, o: [f64; 3], k: f64) {
    match r {
        Ok(m) => {
            let b = m.exact_bounds;
            // centre and bounds brought back to the unshifted, unscaled frame
            let c = [(m.centre[0] - o[0]) / k, (m.centre[1] - o[1]) / k, (m.centre[2] - o[2]) / k];
            println!(
                "CASE {name} exact={} reason={:?} V={:.9} A={:.9} C=({:.9},{:.9},{:.9}) Vn={:.9} An={:.9} bounds={:?}",
                m.exact,
                m.approximation_reason(),
                m.volume,
                m.area,
                m.centre[0],
                m.centre[1],
                m.centre[2],
                m.volume / k.powi(3),
                m.area / (k * k),
                b
            );
            println!("NORM {name} C=({:.9},{:.9},{:.9})", c[0], c[1], c[2]);
        }
        Err(e) => println!("CASE {name} ERR {}", e.message),
    }
    std::io::stdout().flush().unwrap();
}

fn full(d: &Document, id: ItemId) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(), budget())
}

fn tris(d: &Document, id: ItemId) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap())
}

/// Distinct vertices of a mesh in a box, rounded to 1e-6.
fn corner_vertices(name: &str, m: &Mesh, lo: [f64; 3], hi: [f64; 3]) {
    let mut v: Vec<[i64; 3]> = vec![];
    for (_, t) in m.face_triangles() {
        for p in t {
            if (0..3).all(|i| p[i] >= lo[i] && p[i] <= hi[i]) {
                let q = p.map(|x| (x * 1e6).round() as i64);
                if !v.contains(&q) {
                    v.push(q);
                }
            }
        }
    }
    v.sort();
    println!("VERTS {name} n={}", v.len());
    for q in v.iter().take(60) {
        println!("  ({:.6},{:.6},{:.6})", q[0] as f64 / 1e6, q[1] as f64 / 1e6, q[2] as f64 / 1e6);
    }
}

fn corner_triangles(name: &str, m: &Mesh, lo: [f64; 3], hi: [f64; 3]) {
    let mut n = 0;
    let mut total = 0.;
    for (f, t) in m.face_triangles() {
        if t.iter().any(|p| (0..3).all(|i| p[i] >= lo[i] && p[i] <= hi[i])) {
            let e1 = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
            let e2 = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
            let c = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            let a = 0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
            total += a;
            if n < 80 {
                println!("  TRI {name} face={f} area={a:.6} n=({:.3},{:.3},{:.3}) {:?}", c[0] / (2. * a), c[1] / (2. * a), c[2] / (2. * a),
                    t.map(|p| p.map(|x| (x * 1e4).round() / 1e4)));
            }
            n += 1;
        }
    }
    println!("TRIS {name} n={n} area={total:.6}");
}

#[test]
fn review_cu_probe2() {
    let o0 = [0.; 3];
    for op in [Fillet, Pair] {
        let (d, id) = make(false, 1., op, false, o0);
        let m = full(&d, id).unwrap();
        corner_triangles(&format!("F1{op:?}/two"), &m, [7.9, -1e-9, 2.2], [8.1, 0.25, 4.01]);
        let (d, id) = make(false, 1., op, true, o0);
        let m = tris(&d, id).unwrap();
        corner_triangles(&format!("F1{op:?}/mid"), &m, [7.9, -1e-9, 2.2], [8.1, 0.25, 4.01]);
    }
    for (fill, ch) in [(true, true), (true, false), (false, true)] {
        let name = format!("box0 fillet={fill} chamfer={ch}");
        begin(&name);
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 30., height: 40., depth: 15. });
        let mut id = b;
        if fill {
            id = d.fillet(id, 2., vec![[0., -20., 7.5]]).unwrap();
        }
        if ch {
            id = d.chamfer(id, 1., vec![[15., 0., 7.5]]).unwrap();
        }
        let r = full(&d, id);
        if let Ok(m) = &r {
            if fill && ch {
                corner_vertices("box0 bottom +X", m, [13.5, -20.000001, -8.], [15.5, -19.999999, 8.]);
            }
        }
        show(&name, r, o0, 1.);
        if fill && ch {
            show(&format!("{name} tris"), tris(&d, id), o0, 1.);
        }
    }
}

#[test]
#[ignore]
fn review_cu_probe() {
    let o0 = [0.; 3];
    // 1. Every cell of interpolated_lofts_and_exact_twins: the two-section build (twin or fallback)
    //    and the three-section triangle body.
    for round in [false, true] {
        for k in [1., 2.] {
            for op in [Stock, Fillet, Chamfer, Pair, Trio, Side, Bottom, Square] {
                if matches!(op, Side | Bottom | Square) && (round || k == 2.) {
                    continue;
                }
                let name = format!("{}{k}{op:?}", if round { "R" } else { "F" });
                begin(&format!("{name}/two"));
                let (d, id) = make(round, k, op, false, o0);
                show(&format!("{name}/two"), full(&d, id), o0, k);
                begin(&format!("{name}/mid"));
                let (d, id) = make(round, k, op, true, o0);
                show(&format!("{name}/mid"), tris(&d, id), o0, k);
            }
        }
    }
    // Where the third edge of the chain is: vertices near the bottom +X edge of F1Pair.
    let (d, id) = make(false, 1., Pair, false, o0);
    if let Ok(m) = full(&d, id) {
        corner_vertices("F1Pair/two bottom +X", &m, [6.5, -1e-9, -5.], [8.5, 1e-6, 5.]);
        corner_vertices("F1Pair/two +X face low", &m, [7.9, -1e-9, 0.], [8.7, 4.5, 5.]);
    }
    // 2. The saved parts of review_bq_saved_files.
    for (op, file, id) in [
        ("Chamfer", "chamfer-large", 5),
        ("Side", "chamfer-side", 5),
        ("Fillet", "fillet-small", 5),
        ("Pair", "together", 6),
        ("Trio", "together", 7),
    ] {
        let path = format!(
            "{}/../../docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-{file}.solid.unchecked",
            env!("CARGO_MANIFEST_DIR")
        );
        let d = Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        begin(&format!("B{op}/full"));
        show(&format!("B{op}/full"), full(&d, id), o0, 1.);
        begin(&format!("B{op}/tris"));
        show(&format!("B{op}/tris"), tris(&d, id), o0, 1.);
    }
    // 5a. Far from the origin and at other scales (N-602).
    for (o, k) in [([1000., -700., 2500.], 1.), ([0., 0., 0.], 0.37), ([-3000., 1500., 400.], 3.)] {
        for op in [Chamfer, Side, Bottom, Pair, Trio] {
            for round in [false, true] {
                if round && op != Chamfer {
                    continue;
                }
                let name = format!("off{:?}k{k}{}{op:?}", o, if round { "R" } else { "F" });
                begin(&name);
                let (d, id) = make(round, k, op, false, o);
                show(&name, full(&d, id), o, k);
            }
        }
    }
    // 5b. The control: a Chamfer that runs on over a Fillet on a box (all angles 90).
    for (fill, ch) in [(true, true), (true, false), (false, true)] {
        let name = format!("box fillet={fill} chamfer={ch}");
        begin(&name);
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 30., height: 40., depth: 15. });
        d.set_position(b, [0., 20., 0.]);
        let mut id = b;
        if fill {
            id = d.fillet(id, 2., vec![[0., 0., 7.5]]).unwrap();
        }
        if ch {
            id = d.chamfer(id, 1., vec![[15., 20., 7.5]]).unwrap();
        }
        let r = full(&d, id);
        if let Ok(m) = &r {
            if fill && ch {
                corner_vertices("box bottom +X", m, [13.5, -1e-9, -8.], [15.5, 1e-6, 8.]);
            }
        }
        show(&name, r, o0, 1.);
    }
    // 5c. Tapered stock the tests do not have.
    //  (i) inward taper 20x10 at y=0 to 12x6 at y=30, Chamfer 1 on the top +Z edge.
    //  (ii) leaning prism 16x8 at y=0 to 16x8 at y=40 shifted +10 in x, Chamfer 1 on top +X
    //       edge and on top -X edge.
    for (name, pick) in [
        ("taper-in top+Z", Some([0., 30., 3.])),
        ("taper-in stock", None),
    ] {
        begin(name);
        let mut d = Document::new();
        let mut ids = vec![];
        for (y, w, h) in [(0., 20., 10.), (30., 12., 6.)] {
            let s = d.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap();
            d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [w, h] }).unwrap();
            ids.push(s);
        }
        let mut id = d.loft(&ids).unwrap();
        if let Some(p) = pick {
            id = d.chamfer(id, 1., vec![p]).unwrap();
        }
        show(name, full(&d, id), o0, 1.);
    }
    for (name, pick) in [
        ("lean top+X", Some([18., 40., 0.])),
        ("lean top-X", Some([2., 40., 0.])),
        ("lean stock", None),
    ] {
        begin(name);
        let mut d = Document::new();
        let mut ids = vec![];
        for (x, y) in [(0., 0.), (10., 40.)] {
            let s = d.add_sketch_placed(Plane::Xz, [x, y, 0.], [0.; 3]).unwrap();
            d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [16., 8.] }).unwrap();
            ids.push(s);
        }
        let mut id = d.loft(&ids).unwrap();
        if let Some(p) = pick {
            id = d.chamfer(id, 1., vec![p]).unwrap();
        }
        show(name, full(&d, id), o0, 1.);
    }
    let _ = Segment::Line { to: [0.; 2] };
}
