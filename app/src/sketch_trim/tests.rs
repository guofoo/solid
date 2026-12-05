//! Rulings I and 4: the thing under the pointer is the thing clicked, whatever its kind. A
//! table: the kind of the nearest thing (drawing curve, construction curve, reference edge,
//! point) by the kind of the next by whether the next is inside the pick distance. A drawing
//! curve nearest is cut and nothing else is; anything else nearest is the model's refusal in
//! the model's words, and the saved bytes are the old ones.
use super::*;
use solid_engine::{Engine, MeshEngine, ProjectedCurve, Segment};
use solid_model::{LooseCurve, SketchPoint::At};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Drawing,
    Construction,
    Reference,
    Point,
}

const KINDS: [Kind; 4] = [Kind::Drawing, Kind::Construction, Kind::Reference, Kind::Point];

/// A sketch on the top face of an 80 by 60 box, whose long edge lies along y = 30.
fn sketch_on_box(s: &mut State) -> (ItemId, solid_engine::ProjectedEdge) {
    let stock = s.doc.add(solid_model::ShapeKind::Box);
    s.doc.set_shape(stock, solid_model::Shape::Box { width: 80., height: 10., depth: 60. });
    let body = MeshEngine::new().build(&s.doc.tagged_solid_of(stock).unwrap()).unwrap();
    let f = body.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = body.sketch_support(f).unwrap();
    let frame = body.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = body.project_edges(&name, frame).unwrap();
    let sk = s.doc.add_sketch(plane);
    s.doc.attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let edge = edges
        .iter()
        .find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if a[1] == 30. && b[1] == 30.))
        .unwrap()
        .clone();
    (sk, edge)
}

/// Adds the thing of this kind along y (a line from x = -20 to 20, or a point at x = -10);
/// a reference edge is the box's edge at y = 30 whatever y is asked.
fn add(s: &mut State, id: ItemId, kind: Kind, y: f64, edge: &solid_engine::ProjectedEdge) -> (Option<u32>, Option<u32>) {
    let (a, b) = ([-20., y], [20., y]);
    match kind {
        Kind::Drawing => (Some(s.doc.sketch_add_path(id, a, &[Segment::Line { to: b }], &[]).unwrap()[0]), None),
        Kind::Construction => (Some(s.doc.sketch_add_curve(id, LooseCurve::Line { a: At(a), b: At(b) }).unwrap()), None),
        Kind::Reference => (Some(s.doc.convert_edges(id, std::slice::from_ref(edge), false).unwrap()[0]), None),
        Kind::Point => (None, Some(s.doc.sketch_add_point(id, [-10., y], &[]).unwrap())),
    }
}

fn length(g: &solid_engine::SketchGeometry, k: u32) -> f64 {
    let (p, q) = g.curves.iter().find(|c| c.0 == k).unwrap().1.ends().unwrap();
    let at = |p: u32| g.points.iter().find(|r| r.0 == p).unwrap().1;
    (at(q)[0] - at(p)[0]).hypot(at(q)[1] - at(p)[1])
}

fn cell(nearest: Kind, next: Kind, inside: bool) -> Result<(), String> {
    let reach = 1.;
    let gap = if inside { 0.55 } else { 2.95 };
    // The click is 0.05 from the nearest thing and `gap` from the next, on the other side; the
    // reference edge stands at y = 30, so the click is placed from it when it is one of the two.
    let click_y = match (nearest, next) {
        (Kind::Reference, _) => 30.05,
        (_, Kind::Reference) => 30. - gap,
        _ => 10.,
    };
    let mut s = State::default();
    let (id, edge) = sketch_on_box(&mut s);
    // A drawn cutter across everything, so that any line could be cut.
    s.doc.sketch_add_path(id, [5., click_y - 5.], &[Segment::Line { to: [5., click_y + 5.] }], &[]).unwrap();
    let near = add(&mut s, id, nearest, if nearest == Kind::Reference { 30. } else { click_y - 0.05 }, &edge);
    let far = add(&mut s, id, next, if next == Kind::Reference { 30. } else { click_y + gap }, &edge);
    s.enter_editor(id, SketchTool::Trim, vec![]);
    let before = s.doc.to_json();
    let lengths = |s: &State| {
        let g = s.doc.sketch_geometry(id).unwrap();
        [near.0, far.0].map(|k| k.map(|k| length(&g, k)))
    };
    let was = lengths(&s);
    let answer = s.trim_at([-10., click_y], reach);
    let unchanged = s.doc.to_json() == before;
    match nearest {
        Kind::Drawing => {
            let name = s.doc.sketch_curve_name(id, near.0.unwrap()).unwrap();
            let now = lengths(&s);
            let cut = now[0].is_some_and(|l| (l - 15.).abs() < 1e-9);
            if !answer.starts_with(&format!("Trimmed {name} ")) || !cut || now[1] != was[1] {
                return Err(format!("{answer}: lengths {was:?} -> {now:?}"));
            }
        }
        Kind::Construction => {
            let name = s.doc.sketch_curve_name(id, near.0.unwrap()).unwrap();
            let words = format!("{name} is construction geometry: it marks where Trim cuts and is not cut itself. Click a drawing curve to trim.");
            if answer != words || !unchanged {
                return Err(format!("{answer} (bytes unchanged: {unchanged})"));
            }
        }
        Kind::Reference => {
            if answer != "Use Release Reference before trimming a converted edge." || !unchanged {
                return Err(format!("{answer} (bytes unchanged: {unchanged})"));
            }
        }
        Kind::Point => {
            let p = near.1.unwrap();
            let words = s.doc.sketch_trim_point(id, p);
            if answer != words || !unchanged {
                return Err(format!("{answer} (bytes unchanged: {unchanged})"));
            }
        }
    }
    Ok(())
}

#[test]
fn the_nearest_thing_is_the_one_clicked_whatever_its_kind() {
    let mut failed = Vec::new();
    let mut count = 0;
    for nearest in KINDS {
        for next in KINDS {
            // One reference edge only: the box has one edge along y = 30.
            if nearest == Kind::Reference && next == Kind::Reference {
                continue;
            }
            for inside in [true, false] {
                count += 1;
                if let Err(why) = cell(nearest, next, inside) {
                    failed.push(format!("nearest {nearest:?}, next {next:?} {}: {why}", if inside { "inside" } else { "outside" }));
                }
            }
        }
    }
    assert_eq!(count, 30);
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}

/// Finding 3 of the second replay: a click at the centre of a free-standing point, a quarter of
/// a millimetre above a line, is the point, and nothing is cut.
#[test]
fn a_click_on_a_free_standing_point_trims_nothing() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../crates/model/tests/trim_meetings/parts/loose-point-input.solid");
    let mut s = State::default();
    s.doc = Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let id = s.doc.items().iter().find(|i| features::sketch(&s.doc, i.id).is_some()).unwrap().id;
    let g = s.doc.sketch_geometry(id).unwrap();
    let (p, at) = *g.points.iter().find(|(_, q)| (q[0] - 12.).abs() < 1e-9 && (q[1] - 0.25).abs() < 1e-9).unwrap();
    s.enter_editor(id, SketchTool::Trim, vec![]);
    let before = s.doc.to_json();
    let answer = s.trim_at(at, 1.);
    assert_eq!(answer, s.doc.sketch_trim_point(id, p));
    assert_eq!(s.doc.to_json(), before);
}

mod exits;
