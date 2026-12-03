//! Review H throw-away: a ring of points with one Hole, edited (file version 35, N-080).
use solid_engine::{Constraint, Engine, Mesh, MeshEngine};
use solid_model::{Document, HoleSpec, ItemId, Shape, ShapeKind, SketchDatum, SketchPatternLayout, SketchPatternMember};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const W: f64 = 100.; const H: f64 = 10.; const D: f64 = 60.;
fn bore() -> f64 { PI * 2.5f64.powi(2) * H }

fn build(doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    MeshEngine::new().build(&doc.tagged_solid_of(id).unwrap()).map_err(|e| e.message)
}
fn vol(doc: &Document, id: ItemId) -> String {
    match build(doc, id) { Ok(m) => format!("exact={} {:.4}", m.exact, m.volume), Err(e) => format!("ERR {e}") }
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
    eprintln!("6: {} hand {:.4}", vol(&doc, hole), W*H*D - 6.*bore());
    let saved6 = doc.to_json();
    for n in [8usize, 6, 2, 1, 100, 24] {
        let r = doc.edit_sketch_pattern_members(sketch, copies[0], ring(n));
        let pts = doc.sketch_hole_points(sketch).len();
        eprintln!("count {n}: edit={:?} points={pts} body {} hand {:.4}", r.as_ref().map(|v| v.len()).map_err(|e| e.clone()), vol(&doc, hole), W*H*D - pts as f64 * bore());
    }
    // undo through each
    let mut k = 0; while doc.undo() { k += 1; if doc.to_json() == saved6 { break; } }
    eprintln!("undo steps back to 6: {k}, same bytes as saved6: {}", doc.to_json() == saved6);
    let back = Document::from_json(&saved6).unwrap();
    assert_eq!(back.to_json(), saved6);
}

#[test]
fn review_h_ring_deletes_and_dimension() {
    let (mut doc, _, sketch, seed, copies, hole) = setup();
    let SketchPatternMember::Point(copy3) = copies[2] else { panic!() };
    let r = doc.sketch_remove_points(sketch, &[seed]);
    eprintln!("delete seed: {:?}; points now {}; body {}", r, doc.sketch_hole_points(sketch).len(), vol(&doc, hole));
    if r.is_ok() { doc.undo(); }
    let r = doc.sketch_remove_points(sketch, &[copy3]);
    eprintln!("delete copy: {:?}; points now {}", r, doc.sketch_hole_points(sketch).len());
    if r.is_ok() { doc.undo(); }
    // A dimension from the origin to a copied point (distance), and to the seed.
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    let before = doc.sketch_hole_points(sketch);
    let r = doc.sketch_constrain_many(sketch, &[Constraint::Distance(pivot, copy3, 25.)]);
    let after = doc.sketch_hole_points(sketch);
    eprintln!("distance 25 to copy 3: {:?}", r);
    for ((_, a), (_, b)) in before.iter().zip(&after) { eprintln!("   {:?} -> {:?}  r={:.4}", a, b, b[0].hypot(b[1])); }
    eprintln!("   body {}", vol(&doc, hole));
    if r.is_ok() { doc.undo(); }
    let r = doc.sketch_constrain_many(sketch, &[Constraint::Distance(pivot, seed, 25.)]);
    let after = doc.sketch_hole_points(sketch);
    eprintln!("distance 25 to seed: {:?}", r);
    for (_, b) in &after { eprintln!("   r={:.4} angle={:.3}", b[0].hypot(b[1]), b[1].atan2(b[0]).to_degrees()); }
}

#[test]
fn review_h_ring_chamfer_on_hole_5_then_count_4() {
    let (mut doc, _, sketch, _, copies, hole) = setup();
    let mesh = build(&doc, hole).unwrap();
    // rim circles at the top, diameter 5
    let mut rims: Vec<(usize, [f64; 3])> = (0..mesh.edge_info.len()).filter_map(|i| mesh.round_edge(i).map(|r| (i, r)))
        .filter(|(_, r)| (r.diameter - 5.).abs() < 1e-6 && (r.center[1] - H / 2.).abs() < 1e-6)
        .map(|(i, r)| (i, r.center)).collect();
    rims.sort_by(|a, b| a.1[2].atan2(a.1[0]).total_cmp(&b.1[2].atan2(b.1[0])));
    let pts = doc.sketch_hole_points(sketch);
    eprintln!("points: {:?}", pts);
    eprintln!("rims: {:?}", rims.iter().map(|(_, c)| [(c[0]*1000.).round()/1000., (c[2]*1000.).round()/1000.]).collect::<Vec<_>>());
    // Hole 5 = the fifth point in order (slot 4, 240 degrees in sketch u,v). Find its world rim by matching the sketch angle.
    let (_, [u, v]) = pts[4];
    eprintln!("hole 5 sketch point ({u:.3},{v:.3})");
    // The edge whose centre is closest to (u, ?, v) under either sign convention; print both
    let (edge, centre) = rims.iter().min_by(|a, b| {
        let d = |c: &[f64; 3]| ((c[0] - u).powi(2) + (c[2] + v).powi(2)).min((c[0] - u).powi(2) + (c[2] - v).powi(2));
        d(&a.1).total_cmp(&d(&b.1))
    }).unwrap();
    let mid = mesh.edge(*edge as u32).unwrap().middle;
    eprintln!("chamfer on rim at centre {centre:?}, middle {mid:?}");
    let chamfer = doc.chamfer(hole, 0.5, vec![mid]).unwrap();
    let built = build(&doc, chamfer).unwrap();
    doc.set_pick_names(chamfer, built.captured_picks().to_vec());
    eprintln!("names captured: {:?}", built.captured_picks().iter().map(|n| n.as_ref().map(|n| n.description.clone())).collect::<Vec<_>>());
    let cham = PI * 0.25 * 2.5 * 2. - 0.0; // approx: ring of triangle 0.5x0.5/2 at radius ~2.5+0.5/3
    let chamfer_vol = 0.5 * 0.5 * 0.5 * TAU * (2.5 + 0.5 / 3.);
    eprintln!("with chamfer: {} hand {:.4} ({cham:.3})", vol(&doc, chamfer), W*H*D - 6.*bore() - chamfer_vol);
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    let r = doc.edit_sketch_pattern_members(sketch, copies[0], SketchPatternLayout::Ring { count: 4, pivot });
    eprintln!("count 6 -> 4: {:?}", r.map(|v| v.len()));
    eprintln!("points: {:?}", doc.sketch_hole_points(sketch));
    eprintln!("after: hole {} | chamfer {} | hand without chamfer {:.4}", vol(&doc, hole), vol(&doc, chamfer), W*H*D - 4.*bore());
    if let Ok(m) = build(&doc, chamfer) {
        let cones: Vec<_> = (0..m.face_info.len()).filter_map(|i| m.face_description(i).map(|s| s.to_string())).filter(|s| s.contains("Chamfer")).collect();
        eprintln!("chamfer faces: {cones:?}");
    }
    doc.undo();
    eprintln!("undo: chamfer {}", vol(&doc, chamfer));
}

#[test]
fn review_h_ring_undo_one_step_per_edit() {
    let (mut doc, _, sketch, _, copies, hole) = setup();
    let pivot = doc.sketch_datum(sketch, SketchDatum::Origin).unwrap();
    for n in [8usize, 6, 2, 100, 3] {
        let before = doc.to_json();
        let vb = vol(&doc, hole);
        doc.edit_sketch_pattern_members(sketch, copies[0], SketchPatternLayout::Ring { count: n, pivot }).unwrap();
        let after = doc.to_json();
        assert!(doc.undo());
        let undone = doc.to_json();
        eprintln!("edit to {n}: one undo restores bytes: {}; volume {} -> {}", undone == before, vb, vol(&doc, hole));
        if undone != before {
            let (a, b): (Vec<_>, Vec<_>) = (before.lines().collect(), undone.lines().collect());
            for (i, (x, y)) in a.iter().zip(&b).enumerate() { if x != y { eprintln!("   line {i}: {x} | {y}"); } }
            eprintln!("   lines {} vs {}", a.len(), b.len());
        }
        assert!(doc.redo());
        eprintln!("   redo restores bytes: {}", doc.to_json() == after);
    }
}
