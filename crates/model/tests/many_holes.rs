//! v0.31: more than one exact group of holes (EXACT_GROUP_LIMIT is 32) is cut group by
//! group and stays exact. Kept apart from sketch_holes.rs so it runs on a quiet machine.
#![allow(dead_code)]
use solid_engine::{Constraint, Engine, Mesh, MeshEngine, ProjectedCurve, ProjectedEdge};
use solid_model::{Document, HoleKind, HoleSpec, ItemId, Metric, Shape, ShapeKind};
use std::f64::consts::PI;
use std::sync::Arc;

const W: f64 = 100.;
const H: f64 = 10.;
const D: f64 = 60.;

fn counterbore_m5() -> (HoleSpec, f64) {
    HoleSpec::preset(HoleKind::Counterbore, Metric::named("M5").unwrap())
}

/// Removed by one through M5 counterbore in a plate H thick: the seat 10 x 5.4, the rest 5.5.
fn m5_counterbore_volume() -> f64 {
    PI * 25. * 5.4 + PI * 2.75f64.powi(2) * (H - 5.4)
}

struct Plate {
    doc: Document,
    plate: ItemId,
    sketch: ItemId,
    engine: MeshEngine,
    /// The four converted boundary lines: u = +W/2, u = -W/2, v = +D/2, v = -D/2.
    sides: [u32; 4],
}

fn plate_with_sketch() -> Plate {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: W, height: H, depth: D });
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let f = mesh.face_at([0., H / 2., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let side = |axis: usize, at: f64| -> ProjectedEdge {
        edges.iter().find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if a[axis] == at && b[axis] == at))
            .unwrap_or_else(|| panic!("no boundary line at {axis} = {at}")).clone()
    };
    let lines = [side(0, W / 2.), side(0, -W / 2.), side(1, D / 2.), side(1, -D / 2.)];
    let ids = doc.convert_edges(sketch, &lines, true).unwrap();
    Plate { doc, plate, sketch, engine, sides: [ids[0], ids[1], ids[2], ids[3]] }
}

impl Plate {
    /// A point dimensioned `du` from the nearer u side and `dv` from the nearer v side.
    fn point(&mut self, corner: [f64; 2], du: f64, dv: f64) -> (u32, [u32; 2]) {
        let at = [corner[0] * (W / 2. - du), corner[1] * (D / 2. - dv)];
        let p = self.doc.sketch_add_point(self.sketch, at, &[]).unwrap();
        let u_line = if corner[0] > 0. { self.sides[0] } else { self.sides[1] };
        let v_line = if corner[1] > 0. { self.sides[2] } else { self.sides[3] };
        let dims = self.doc.sketch_constrain_many(self.sketch, &[
            Constraint::DistanceToLine(p, u_line, du),
            Constraint::DistanceToLine(p, v_line, dv),
        ]).unwrap();
        (p, [dims[0], dims[1]])
    }

    fn body(&mut self, id: ItemId) -> Arc<Mesh> {
        let solid = self.doc.tagged_solid_of(id).unwrap();
        self.engine.build(&solid).unwrap_or_else(|e| panic!("{e}"))
    }

    fn error(&mut self, id: ItemId) -> String {
        let solid = self.doc.tagged_solid_of(id).unwrap();
        self.engine.build(&solid).err().expect("the build should fail").message
    }
}

/// Centres (x, z) of the round edges of this diameter at height y, in the body's frame, sorted.
fn circles(mesh: &Mesh, diameter: f64, y: f64) -> Vec<[f64; 2]> {
    let mut found: Vec<[f64; 2]> = (0..mesh.edge_info.len())
        .filter_map(|i| mesh.round_edge(i))
        .filter(|r| (r.diameter - diameter).abs() < 1e-6 && (r.center[1] - y).abs() < 1e-6)
        .map(|r| [r.center[0], r.center[2]])
        .collect();
    found.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    found.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
    found
}

fn abs_sorted(points: &[[f64; 2]]) -> Vec<[i64; 2]> {
    let mut out: Vec<_> = points.iter().map(|p| [(p[0].abs() * 1e6).round() as i64, (p[1].abs() * 1e6).round() as i64]).collect();
    out.sort();
    out
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4 * b.abs().max(1.)
}

/// More than one exact group: the holes are cut 32 at a time and the part stays exact.
fn grid_of_holes(columns: u32, rows: u32, spacing: [f64; 2], depth: Option<f64>) {
    let mut p = plate_with_sketch();
    for i in 0..columns {
        for j in 0..rows {
            let at = [spacing[0] * (f64::from(i) - f64::from(columns - 1) / 2.), spacing[1] * (f64::from(j) - f64::from(rows - 1) / 2.)];
            p.doc.sketch_add_point(p.sketch, at, &[]).unwrap();
        }
    }
    let n = f64::from(columns * rows);
    let hole = p.doc.hole_at_sketch_points(p.plate, p.sketch, HoleSpec::default(), 3., depth).unwrap();
    assert_eq!(p.doc.hole_positions_text(hole).unwrap(), format!("At the {n} points of Sketch 1"));
    // The display worker's final answer: one exact build of up to 120 s of CPU.
    let (body, cost) = solid_engine::exact_cost(|| final_body(&p.doc, hole));
    eprintln!("{n} {} holes: exact={} cpu_s={:.1} booleans={} integrals={} faces={}",
        if depth.is_some() { "blind" } else { "through" }, body.exact, cost.cpu.as_secs_f64(),
        cost.booleans, cost.volume_integrals, cost.faces_integrated);
    let expected = W * H * D - n * PI * 1.5f64.powi(2) * depth.unwrap_or(H);
    assert!(body.exact, "{:?}", body.approximation_reason());
    assert!(close(body.volume, expected), "{} {expected}", body.volume);
    assert_eq!(circles(&body, 3., H / 2. - depth.unwrap_or(H)).len(), (columns * rows) as usize);
    // Each hole's wall is named by its own point, also in the later groups.
    let walls: std::collections::BTreeSet<_> = body.face_names.iter().flatten()
        .filter(|n| n.faces.first().is_some_and(|f| f.role == "wall"))
        .map(|n| format!("{:?}", n.faces)).collect();
    assert_eq!(walls.len(), (columns * rows) as usize);
}

const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn final_body(doc: &Document, id: ItemId) -> Arc<Mesh> {
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = solid_engine::DisplayWorker::new(move || { let _ = tx.send(()); });
    worker.submit(solid_engine::Job { revision: 1, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
    loop {
        rx.recv_timeout(GATE_WAIT).expect("waiting for the display worker's final answer");
        while let Some((built, finalized)) = worker.poll() {
            if finalized {
                return built.bodies[0].1.clone().unwrap_or_else(|e| panic!("{e}"));
            }
        }
    }
}

/// One test, so the builds do not share the machine with each other: each is checked on
/// the display worker's final answer, one exact build of up to 120 s of CPU.
#[test]
fn forty_blind_and_a_hundred_through_holes_stay_exact() {
    grid_of_holes(8, 5, [10., 10.], Some(3.));
    grid_of_holes(10, 10, [9., 5.5], None);
    // A hundred blind holes ran out of the old 15 s; they take about 19 s and end exact.
    grid_of_holes(10, 10, [9., 5.5], Some(3.));
}

