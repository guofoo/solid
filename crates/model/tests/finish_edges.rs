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

/// refgone2 round 6 (review AL's fifth read, N-254): what is said once is the sentence, not
/// the edge. The model's one function says each distinct sentence once, and one true of more
/// than one edge says how many inside itself; the counts stay counts of edges. From the lists:
/// edges alike (1, 2, 3); two groups of two alike on one row (the reviewer's `groups`); two
/// edges sharing one sentence of two (the reviewer's `partial`); two edges of different
/// lengths. The records are a Fillet's on the box, each found as another edge of the body, the
/// top front edge's name: an end no longer at the right (or the left) face, or at a face no
/// longer made. The real documents of these forms are the app's cells (`edge_edit::tests`).
#[test]
fn each_distinct_sentence_is_said_once_with_how_many_edges_it_is_true_of() {
    use solid_engine::{PickName, SurfaceName, UnheldEnd};
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let f = d.fillet(b, 1., vec![TOP_FRONT]).unwrap();
    let face = |item: u64, role: &str| SurfaceName { item, role: role.into(), curve: None, parents: vec![] };
    let record = |edge: usize, length: f64, missing: &[&str], gone: bool| UnheldEnd {
        owner: f, name: PickName::new(vec![face(b, "top"), face(b, "front")], String::new()),
        missing: missing.iter().map(|r| face(b, r)).collect(), gone: if gone { vec![face(99, "side")] } else { vec![] }, length, edge: Some(edge), split: false,
    };
    let subject = "The edge Box 1 edge (top / front)";
    let right = |more: &str, length: u32| match more {
        "" => format!("{subject} no longer ends at the right of Box 1 where it was picked; it is rounded from end to end, {length} mm"),
        more => format!("{subject} and {more} no longer end at the right of Box 1 where they were picked; each is rounded from end to end, {length} mm"),
    };
    let left = format!("{subject} and 1 more edge that reads the same no longer end at the left of Box 1 where they were picked; each is rounded from end to end, 45 mm");
    let gone = |more: &str| match more {
        "" => format!("{subject} ended at a face that is no longer made where it was picked, and that face is gone; it is rounded from end to end, 100 mm now"),
        more => format!("{subject} and {more} ended at a face that is no longer made where they were picked, and that face is gone; each is rounded from end to end, 100 mm now"),
    };
    let cells: Vec<(&str, Vec<UnheldEnd>, Vec<String>, (usize, usize))> = vec![
        ("one", vec![record(0, 45., &["right"], false)], vec![right("", 45)], (1, 0)),
        ("two alike", (0..2).map(|e| record(e, 45., &["right"], false)).collect(), vec![right("1 more edge that reads the same", 45)], (2, 0)),
        ("three alike", (0..3).map(|e| record(e, 45., &["right"], false)).collect(), vec![right("2 more edges that read the same", 45)], (3, 0)),
        ("two groups", vec![record(0, 45., &["right"], false), record(1, 45., &["left"], false), record(2, 45., &["right"], false), record(3, 45., &["left"], false)],
            vec![right("1 more edge that reads the same", 45), left.clone()], (4, 0)),
        ("partial", vec![record(0, 100., &[], true), record(1, 100., &["right"], true)], vec![gone("1 more edge that reads the same"), right("", 100)], (1, 1)),
        ("partial, reversed", vec![record(0, 100., &["right"], true), record(1, 100., &[], true)], vec![right("", 100), gone("1 more edge that reads the same")], (1, 1)),
        ("different lengths", vec![record(0, 50., &["right"], false), record(1, 40., &["right"], false)], vec![right("", 50), right("", 40)], (2, 0)),
    ];
    let mut faults = vec![];
    for (cell, records, expected, counts) in cells {
        let words = d.unheld_words(&records, true);
        if words.sentences != expected || (words.elsewhere, words.gone) != counts {
            faults.push(format!("{cell}: {:?}, {} ending elsewhere, {} gone; not {expected:?}, {counts:?}", words.sentences, words.elsewhere, words.gone));
        }
        let mut seen = std::collections::HashSet::new();
        if let Some(twice) = words.text().split(". ").find(|s| !seen.insert(s.to_string())) { faults.push(format!("{cell}: said twice, {twice:?}")); }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

// refgone2 round 5, A4 (ii), had a cell here of an end at a side of a Loft, on which the test
// of the face's curve and the old test of the words' suffix differ. Review AL's fifth read
// (N-254, its `loft5.txt`) found that no document the app can make holds such a record: a
// Loft's side faces carry no name, so a stored edge's end at a Loft has no face. The cell was
// of an invented record, and is taken out.
