//! Review K, sketch8a: the sheave's notice, and what each dimension reads as.
use solid_engine::{Constraint::*, Outline, Plane, Segment};
use solid_model::{Document, SketchDatum};
#[test]
fn zzk_s8a_sheave_and_labels() {
    let text = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid");
    let mut d = Document::from_json(text).unwrap();
    let g = d.sketch_geometry(1).unwrap();
    let dia = g.constraints.iter().find(|(id, c)| c.dimension_value() == Some(80.) && d.sketch_constraint_name(1, *id).unwrap_or_default().contains("Diameter")).map(|r| r.0);
    println!("S8A sheave: Sketch 1's Ø80 is {dia:?} ({:?})", dia.and_then(|k| d.sketch_constraint_name(1, k)));
    if let Some(k) = dia {
        let r = d.sketch_set_dimension(1, k, 100.);
        println!("S8A sheave Ø80 -> 100: {r:?}; notices {:?}; revolve notices {:?}", d.sketch_motion_notices(), d.revolve_notices());
        d.undo();
        println!("S8A   after Undo: notices {:?}", d.sketch_motion_notices());
        d.redo();
        println!("S8A   after Redo: notices {:?}", d.sketch_motion_notices());
        d.undo();
        println!("S8A   after Undo again: notices {:?}", d.sketch_motion_notices());
    }
    // Labels: a point at (10, 5); a centreline (construction), a drawn line, the sketch's Vertical axis.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [15., 10.], size: [10., 10.] }).unwrap();
    d.sketch_add_path(s, [0., -20.], &[Segment::Line { to: [0., 40.] }], &[]).unwrap(); // a loose line: a centreline
    let g = d.sketch_geometry(s).unwrap();
    let cl = g.curves.last().unwrap().0;
    let vertical = d.sketch_datum(s, SketchDatum::VerticalAxis).unwrap();
    let cases = [("radius to the centreline", DistanceToLine(1, cl, 10.)), ("diameter to the centreline", DiameterToLine(2, cl, 40.)),
                 ("distance to a drawn line (the rectangle's left side)", DistanceToLine(2, 4, 10.)), ("radius to the sketch's Vertical axis", DistanceToLine(1, vertical.into(), 10.)),
                 ("distance point to point", Distance(1, 3, 14.142135623730951))];
    let drawn = [("radius to the same line left drawn", DistanceToLine(1, cl, 10.))];
    // Make Line 5 a centreline (construction), as the Centreline tool would, in the file.
    let text = d.to_json();
    let key = format!("\"id\": {cl}, \"number\": 5, \"type\": \"line\"");
    let marked = match text.find(&key) { Some(i) => { let j = i + text[i..].find('}').unwrap(); format!("{}{}", text[..j].replace(", \"drawing\": true", ""), &text[j..]) } None => { println!("S8A snippet {}", &text[text.find("\"curves\"").unwrap()..].chars().take(400).collect::<String>()); text.clone() } };
    println!("S8A centreline marked in the file: {} | {} cl={}", marked != text, &marked[marked.find(&key).unwrap()-10..marked.find(&key).unwrap()+300], cl);
    for (label, c) in drawn { let mut e = Document::from_json(&text).unwrap(); let k = e.sketch_constrain(s, c).unwrap(); println!("S8A label {label}: {:?}", e.sketch_constraint_name(s, k)); }
    for (label, c) in cases {
        let mut e = Document::from_json(&marked).unwrap();
        match e.sketch_constrain(s, c) {
            Ok(k) => println!("S8A label {label}: {:?}; measure as diameter? {:?}", e.sketch_constraint_name(s, k), e.sketch_axis_measure(s, k)),
            Err(x) => println!("S8A label {label}: refused {x}"),
        }
    }
}

#[test]
fn zzk_s8a_label_on_a_real_centreline() {
    let mut d = Document::from_json(include_str!("../../../docs/notes/2026-12-03/by-hand-7/axis-drift.solid")).unwrap();
    println!("S8B before: {:?} measure {:?}", d.sketch_constraint_name(1, 6), d.sketch_axis_measure(1, 6));
    let r = d.sketch_set_axis_measure(1, 6, false);
    println!("S8B as radius {r:?}: {:?} measure {:?}", d.sketch_constraint_name(1, 6), d.sketch_axis_measure(1, 6));
    // A distance from a profile corner to the centreline added afresh.
    let k = d.sketch_constrain(1, solid_engine::Constraint::DistanceToLine(3, 1, 5.));
    println!("S8B new distance from point 3 to the centreline: {k:?} {:?}", k.as_ref().ok().and_then(|k| d.sketch_constraint_name(1, *k)));
}
