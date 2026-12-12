//! A Fillet's or a Chamfer's edges changed after it is made (v0.34, decision N-091): the new
//! set is one edit that one Undo takes back, it is saved, and the body is the hand figure.
use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, FinishPick, ShapeKind};
use std::f64::consts::PI;

// The default box: 40 x 20 x 30 mm about its centre. Its top front edge runs 40 mm along X,
// its top right edge 30 mm along Z; they meet at a corner whose third edge stays sharp.
const TOP_FRONT: [f64; 3] = [0., 10., 15.];
const TOP_RIGHT: [f64; 3] = [20., 10., 0.];

fn volume(d: &Document, id: u64) -> f64 {
    MeshEngine::new().build(&d.solid_of(id).unwrap()).unwrap().volume
}

fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not within {tolerance} of {b}");
}

#[test]
fn an_edge_added_to_a_fillet_is_one_edit_and_the_body_is_the_hand_figure() {
    let r = 2.;
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let f = d.fillet(b, r, vec![TOP_FRONT]).unwrap();
    let edges = d.finish_edges(f).unwrap();
    assert_eq!((edges.kind, edges.points.len(), edges.input), ("Fillet", 1, b));
    // Along a straight convex edge a fillet takes (1 - pi/4) r^2 per mm.
    let section = (1. - PI / 4.) * r * r;
    near(24000. - volume(&d, f), section * 40., 0.6);
    assert!(d.apply_repick(f, &FinishPick::Edges(vec![TOP_FRONT, TOP_RIGHT]), vec![None, None]));
    // Both edges, less what the two take twice in the corner: the integral over the r-cube of
    // the points outside both quarter circles, r^3 (5/3 - pi/2).
    let both = section * 70. - r.powi(3) * (5. / 3. - PI / 2.);
    near(24000. - volume(&d, f), both, 1.2);
    assert_eq!(d.undo_description().as_deref(), Some("edit to Fillet 1"));
    let saved = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(saved.finish_edges(f).unwrap().points, [TOP_FRONT, TOP_RIGHT]);
    assert!(d.undo());
    assert_eq!(d.finish_edges(f).unwrap().points, [TOP_FRONT]);
    near(24000. - volume(&d, f), section * 40., 0.6);
}

#[test]
fn a_chamfer_takes_an_edge_and_gives_it_back() {
    let s = 2.;
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let c = d.chamfer(b, s, vec![TOP_FRONT, TOP_RIGHT]).unwrap();
    assert_eq!(d.finish_edges(c).unwrap().kind, "Chamfer");
    // A chamfer of size s takes s^2/2 per mm; in the corner the two overlap by s^3/3.
    near(24000. - volume(&d, c), s * s / 2. * 70. - s.powi(3) / 3., 1.);
    assert!(d.apply_repick(c, &FinishPick::Edges(vec![TOP_RIGHT]), vec![None]));
    near(24000. - volume(&d, c), s * s / 2. * 30., 0.5);
    // No edge at all is no Chamfer: the set is refused and nothing changes.
    assert!(!d.apply_repick(c, &FinishPick::Edges(vec![]), vec![]));
    assert_eq!(d.finish_edges(c).unwrap().points, [TOP_RIGHT]);
}

#[test]
fn the_words_say_what_a_click_does_and_why_the_last_edge_stays() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let f = d.fillet(b, 1., vec![TOP_FRONT]).unwrap();
    let edges = d.finish_edges(f).unwrap();
    assert_eq!(edges.status(1), "Fillet 1: 1 edge. Click an edge to add it, a lit edge to take it away. Return or Finish applies; Escape keeps it as it was");
    assert_eq!(edges.last_edge(), "A Fillet needs an edge, so Fillet 1 keeps this one. Delete removes Fillet 1");
    assert_eq!(edges.unchanged(1), "Fillet 1 keeps its 1 edge: nothing changed");
    assert!(d.finish_edges(b).is_none());
}

/// refgone2 round 5, A2 (N-238): the model's one function says words that are the same, word
/// for word, of different edges once, followed by how many more edges they are true of; the
/// counts stay counts of edges. From the lists: edges alike (1, 2, 3), and beside them two
/// edges of different lengths (two sentences, each once). The records are a Fillet's on the
/// box, each found as another edge of the body, the top front edge's name, an end no longer at
/// the right face.
#[test]
fn words_alike_of_different_edges_are_said_once_with_how_many_more() {
    use solid_engine::{PickName, SurfaceName, UnheldEnd};
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let f = d.fillet(b, 1., vec![TOP_FRONT]).unwrap();
    let face = |role: &str| SurfaceName { item: b, role: role.into(), curve: None, parents: vec![] };
    let record = |edge: usize, length: f64| UnheldEnd {
        owner: f, name: PickName::new(vec![face("top"), face("front")], String::new()),
        missing: vec![face("right")], gone: vec![], length, edge: Some(edge),
    };
    let one = |length: f64| d.unheld_words(&[record(0, length)], true).sentences;
    assert_eq!(one(45.).len(), 1);
    assert!(one(45.)[0].ends_with("it is rounded from end to end, 45 mm"), "{:?}", one(45.));
    for (alike, more) in [(1, ""), (2, ". The same is true of 1 more edge that reads the same"), (3, ". The same is true of 2 more edges that read the same")] {
        let records: Vec<_> = (0..alike).map(|e| record(e, 45.)).collect();
        let words = d.unheld_words(&records, true);
        assert_eq!(words.sentences, vec![format!("{}{more}", one(45.)[0])], "{alike} alike");
        assert_eq!((words.elsewhere, words.gone), (alike, 0), "{alike} alike: counted by edge");
    }
    let words = d.unheld_words(&[record(0, 50.), record(1, 40.)], true);
    assert_eq!(words.sentences, vec![one(50.)[0].clone(), one(40.)[0].clone()]);
    assert_eq!(words.elsewhere, 2);
}

/// refgone2 round 5, A4 (ii) (N-223): a face along a curve its sketch no longer has is said so
/// from the face's curve and the sketch, never from the words. The saved input on which that
/// differs from the old test of the words' suffix (" along Curve N"): an end at a side of a
/// Loft, whose curve is still in its first section. Its words are made with the curve's stand-in
/// ("Curve N": a Loft's sketch is not read for the name), and the old test then said "along a
/// curve no longer in its sketch" of a curve that is in it. Beside it the Extrude's side along a
/// curve deleted from its sketch, which both say is no longer in it.
#[test]
fn a_face_along_a_curve_still_in_its_sketch_is_never_said_gone_by_its_words() {
    use solid_engine::{Outline, PickName, Plane, SurfaceName, UnheldEnd};
    let mut d = Document::new();
    let a = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    d.try_sketch_add(a, Outline::Rect { center: [0.; 2], size: [20., 20.] }).unwrap();
    let b = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
    d.try_sketch_add(b, Outline::Rect { center: [0.; 2], size: [10., 10.] }).unwrap();
    let curve = d.sketch_geometry(a).unwrap().curves[0].0;
    let loft = d.loft(&[a, b]).unwrap();
    let s = d.add_sketch(Plane::Xy);
    d.sketch_add(s, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
    let gone = d.sketch_geometry(s).unwrap().curves[0].0;
    let e = d.extrude(s, 10.).unwrap();
    d.sketch_add(s, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    d.sketch_remove_curve(s, gone).unwrap();
    let block = d.add(ShapeKind::Box);
    let f = d.fillet(block, 1., vec![TOP_FRONT]).unwrap();
    let face = |item: u64, role: &str, curve: Option<u32>| SurfaceName { item, role: role.into(), curve, parents: vec![] };
    let said = |at: SurfaceName| {
        let end = UnheldEnd { owner: f, name: PickName::new(vec![face(block, "top", None), face(block, "front", None)], String::new()),
            missing: vec![at], gone: vec![], length: 40., edge: Some(0) };
        d.unheld_words(&[end], true).text()
    };
    let loft_side = said(face(loft, "side", Some(curve)));
    assert!(loft_side.contains(&format!("the side of Loft 1 along Curve {curve} where it was picked")), "{loft_side}");
    let extrude_side = said(face(e, "side", Some(gone)));
    assert!(extrude_side.contains("the side of Extrude 1 along a curve no longer in its sketch where it was picked"), "{extrude_side}");
}
