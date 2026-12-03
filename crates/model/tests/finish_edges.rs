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
