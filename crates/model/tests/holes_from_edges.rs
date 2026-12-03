//! v0.32: Hole From two edges takes any straight edge of the part parallel to the hole's face
//! (N-083), not only the edges of that face: the outer edges of a plate under a joined rim.
//!
//! The cover: a plate W x T x D on the ground, and a rim 2 wide and 3 high joined round the
//! edge of its top. The hole is on the plate's top inside the rim.
use solid_engine::{Engine, FacePick, HolePlacement, Mesh, MeshEngine};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::f64::consts::PI;
use std::sync::Arc;

const T: f64 = 4.;
const RIM: f64 = 3.;

struct Cover {
    doc: Document,
    part: ItemId,
    plate: ItemId,
    outer: ItemId,
    inner: ItemId,
}

fn cover(w: f64, d: f64) -> Cover {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    let outer = doc.add(ShapeKind::Box);
    let inner = doc.add(ShapeKind::Box);
    doc.set_position(plate, [0., T / 2., 0.]);
    for id in [outer, inner] {
        doc.set_position(id, [0., T + RIM / 2., 0.]);
    }
    let rim = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
    let part = doc.combine(CombineMode::Union, &[plate, rim]).unwrap();
    let mut c = Cover { doc, part, plate, outer, inner };
    c.resize(w, d);
    c
}

impl Cover {
    fn resize(&mut self, w: f64, d: f64) {
        self.doc.set_shape(self.plate, Shape::Box { width: w, height: T, depth: d });
        self.doc.set_shape(self.outer, Shape::Box { width: w, height: RIM, depth: d });
        self.doc.set_shape(self.inner, Shape::Box { width: w - 4., height: RIM + 2., depth: d - 4. });
    }
}

fn solid(w: f64, d: f64) -> f64 {
    w * T * d + (w * d - (w - 4.) * (d - 4.)) * RIM
}

fn placement(mesh: &Arc<Mesh>) -> HolePlacement {
    let entry = FacePick { point: [0., T, 0.], normal: [0., 1., 0.] };
    let f = mesh.face_at(entry.point, entry.normal).unwrap() as usize;
    let face = mesh.face_name(f).unwrap().clone();
    HolePlacement::new(mesh, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face)).unwrap()
}

fn edge(mesh: &Mesh, p: &HolePlacement, at: [f64; 3]) -> Result<solid_engine::PickName, String> {
    let i = mesh.edge_at(at).unwrap_or_else(|| panic!("no edge at {at:?}")) as usize;
    p.edge_at(i, at).map_err(|e| e.message)
}

#[test]
fn the_outer_edges_of_the_plate_under_a_joined_rim_place_a_hole_that_follows_them() {
    let (w, d) = (100., 60.);
    let mut c = cover(w, d);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&c.doc.tagged_solid_of(c.part).unwrap()).unwrap();
    assert!(mesh.exact);
    let p = placement(&mesh);
    // The plate's bottom edges at the left end and at the back: edges of the part, not of the face.
    let left = edge(&mesh, &p, [-w / 2., 0., 0.]).unwrap();
    let back = edge(&mesh, &p, [0., 0., -d / 2.]).unwrap();
    let (_, names) = p.from_edges(&[left.clone(), back.clone()]).unwrap();
    let (at, names) = p.at_edge_distances(&names, [8., 8.]).unwrap();
    assert!((at.point[0] - (-w / 2. + 8.)).abs() < 1e-9 && (at.point[2] - (-d / 2. + 8.)).abs() < 1e-9, "{at:?}");
    let hole = c.doc.hole(c.part, 4., None, at).unwrap();
    c.doc.set_pick_names(hole, names);
    assert_eq!(c.doc.hole_edge_distances(hole), Some([8., 8.]));
    for (w, d) in [(100., 60.), (180., 60.), (140., 90.)] {
        c.resize(w, d);
        for doc in [&c.doc, &Document::from_json(&c.doc.to_json()).unwrap()] {
            let body = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
            assert!(body.exact, "{w} x {d}");
            assert!((body.volume - (solid(w, d) - PI * 4. * T)).abs() < 1e-6, "{w} x {d}: {}", body.volume);
            // The drill's rim on the plate's top is 8 from both ends.
            assert!(body.edge_at([-w / 2. + 8. + 2., T, -d / 2. + 8.]).is_some(), "{w} x {d}: the hole is 8 from both edges");
        }
    }
    // Undo and Redo go through the placement.
    let before = c.doc.to_json();
    assert!(c.doc.undo());
    assert!(c.doc.redo());
    assert_eq!(c.doc.to_json(), before);
}

#[test]
fn one_edge_of_the_face_and_one_of_the_part() {
    let (w, d) = (100., 60.);
    let c = cover(w, d);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&c.doc.tagged_solid_of(c.part).unwrap()).unwrap();
    let p = placement(&mesh);
    // The rim's inner wall meets the plate top at x = -(w/2 - 2): an edge of the face.
    let face_edge = edge(&mesh, &p, [-w / 2. + 2., T, 0.]).unwrap();
    let back = edge(&mesh, &p, [0., 0., -d / 2.]).unwrap();
    let (_, names) = p.from_edges(&[face_edge, back]).unwrap();
    let (at, _) = p.at_edge_distances(&names, [6., 8.]).unwrap();
    assert!((at.point[0] - (-w / 2. + 8.)).abs() < 1e-9 && (at.point[2] - (-d / 2. + 8.)).abs() < 1e-9, "{at:?}");
}

#[test]
fn an_edge_that_is_not_parallel_to_the_face_or_two_parallel_edges_are_refused_in_words() {
    let (w, d) = (100., 60.);
    let c = cover(w, d);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&c.doc.tagged_solid_of(c.part).unwrap()).unwrap();
    let p = placement(&mesh);
    // A vertical corner edge of the rim, inside.
    let err = edge(&mesh, &p, [-w / 2. + 2., T + 1.5, -d / 2. + 2.]).unwrap_err();
    assert!(err.ends_with("is not parallel to the hole's face. Pick a straight edge that runs along the face, on it or anywhere on the part."), "{err}");
    // The left and right bottom edges are parallel to each other.
    let left = edge(&mesh, &p, [-w / 2., 0., 0.]).unwrap();
    let right = edge(&mesh, &p, [w / 2., 0., 0.]).unwrap();
    let err = p.from_edges(&[left, right]).unwrap_err().message;
    assert!(err.ends_with("are parallel to each other. Pick two edges that cross, such as the two edges at a corner."), "{err}");
}
