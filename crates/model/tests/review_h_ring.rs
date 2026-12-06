//! Review H's tests that stay (its list, number 8): a ring of points with one Hole, its count
//! edited, with hand figures; a chamfer on a hole the edit removes fails with its reason.
use solid_engine::{DisplayWorker, Engine, Job, Mesh, MeshEngine};
use solid_model::{Document, HoleSpec, ItemId, Shape, ShapeKind, SketchDatum, SketchPatternLayout, SketchPatternMember};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const W: f64 = 100.; const H: f64 = 10.; const D: f64 = 60.;
fn bore() -> f64 { PI * 2.5f64.powi(2) * H }

fn build(doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    MeshEngine::new().build(&doc.tagged_solid_of(id).unwrap()).map_err(|e| e.message)
}

fn setup() -> (Document, ItemId, ItemId, u32, Vec<SketchPatternMember>, ItemId) {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: W, height: H, depth: D });
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(plate).unwrap()).unwrap();
    let f = mesh.face_at([0., H / 2., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let seed = doc.sketch_add_point(sketch, [19., 0.], &[]).unwrap();
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    let copies = doc.create_sketch_pattern_members(sketch, &[SketchPatternMember::Point(seed)], SketchPatternLayout::Ring { count: 6, pivot }).unwrap();
    let hole = doc.hole_at_sketch_points(plate, sketch, HoleSpec::default(), 5., None).unwrap();
    (doc, plate, sketch, seed, copies, hole)
}

#[test]
fn review_h_ring_counts() {
    let (mut doc, _, sketch, _seed, copies, hole) = setup();
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    let ring = |count| SketchPatternLayout::Ring { count, pivot };
    let volume = |doc: &Document| build(doc, hole).unwrap();
    assert!((volume(&doc).volume - (W * H * D - 6. * bore())).abs() < 1e-3);
    for n in [8usize, 6, 2] {
        doc.edit_sketch_pattern_members(sketch, copies[0], ring(n)).unwrap();
        assert_eq!(doc.sketch_hole_points(sketch).len(), n);
        let m = volume(&doc);
        assert!(m.exact && (m.volume - (W * H * D - n as f64 * bore())).abs() < 1e-3, "{n}: {}", m.volume);
    }
    let before = doc.to_json();
    assert_eq!(doc.edit_sketch_pattern_members(sketch, copies[0], ring(1)).unwrap_err(),
        "Enter counts that give between 2 and 200 instances, including the original.");
    assert_eq!(doc.to_json(), before);
    // 100 holes overlap into a groove. The Voronoi cell of a point on a circle is a wedge, so
    // each disc keeps itself less the half-lens beyond each bisector: the union is
    // 100 (pi r^2 - L(2 R sin(pi/100))), r 2.5, R 19, L the lens: 591.0864962 mm2, so 54089.135.
    doc.edit_sketch_pattern_members(sketch, copies[0], ring(100)).unwrap();
    let m = final_answer(&doc, hole, "the exact 100-hole ring");
    assert!(m.exact && (m.volume - 54089.1350).abs() < 1e-3, "{}", m.volume);
    // 24 holes: neighbours overlap by 0.04 mm; exact, against the figure worked with lens areas.
    doc.edit_sketch_pattern_members(sketch, copies[0], ring(24)).unwrap();
    let m = final_answer(&doc, hole, "the exact 24-hole ring");
    assert!(m.exact && (m.volume - 55291.6546).abs() < 1e-3, "{}", m.volume);
}

/// The display worker's final answer: whether an exact body is ready in the first answer's
/// allowance depends on the machine (decision N-078), the final answer does not.
fn final_answer(doc: &Document, id: ItemId, what: &str) -> Arc<Mesh> {
    let (wake, woken) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
    loop {
        woken.recv_timeout(GATE_WAIT).unwrap_or_else(|_| panic!("waiting for {what}"));
        if let Some((built, true)) = worker.poll() {
            break built.bodies.into_iter().next().unwrap().1.unwrap();
        }
    }
}

const GATE_WAIT: std::time::Duration =
    std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

#[test]
fn review_h_ring_chamfer_on_a_removed_hole_fails_with_its_reason() {
    let (mut doc, _, sketch, _, copies, hole) = setup();
    let mesh = build(&doc, hole).unwrap();
    // The rim of hole 5, at (-9.5, 16.454) on the top face.
    let rim = (0..mesh.edge_info.len()).find(|&i| mesh.round_edge(i).is_some_and(|r| (r.diameter - 5.).abs() < 1e-6
        && (r.center[0] + 9.5).abs() < 1e-3 && (r.center[1] - H / 2.).abs() < 1e-6 && (r.center[2] - 16.4545).abs() < 1e-3)).unwrap();
    let chamfer = doc.chamfer(hole, 0.5, vec![mesh.edge(rim as u32).unwrap().middle]).unwrap();
    let with_chamfer = 0.5 * 0.5 * 0.5 * TAU * (2.5 + 0.5 / 3.);
    let m = build(&doc, chamfer).unwrap();
    assert!((m.volume - (W * H * D - 6. * bore() - with_chamfer)).abs() < 1e-3, "{}", m.volume);
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    doc.edit_sketch_pattern_members(sketch, copies[0], SketchPatternLayout::Ring { count: 4, pivot }).unwrap();
    assert!((build(&doc, hole).unwrap().volume - (W * H * D - 4. * bore())).abs() < 1e-3);
    assert_eq!(build(&doc, chamfer).unwrap_err(), "The edge is no longer at the stored point. Pick it again.");
    assert!(doc.undo());
    assert!((build(&doc, chamfer).unwrap().volume - (W * H * D - 6. * bore() - with_chamfer)).abs() < 1e-3);
}
