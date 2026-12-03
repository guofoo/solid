//! Review J throw-away probes: a stored sketch kept as stored (v0.33.7, N-094).
use solid_engine::{Constraint, Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::Document;

fn open_and_report(label: &str, text: &str, extrude: u64) {
    let mut e = MeshEngine::new();
    match Document::from_json(text) {
        Err(err) => println!("STORED {label}: open ERR {err}"),
        Ok(doc) => {
            let m = e.build(&doc.tagged_solid_of(extrude).unwrap());
            let saved = doc.to_json();
            let again = Document::from_json(&saved).map(|d| d.to_json() == saved);
            println!("STORED {label}: notes {:?} modified {} same bytes {} volume {:?} reopened-same {:?}", doc.open_notes(), doc.is_modified(), saved == text,
                m.as_ref().map(|m| (format!("{:.6}", m.volume), m.exact, m.volume_error())).map_err(|e| e.message.clone()), again);
            let g = doc.sketch_geometry(1).unwrap();
            println!("      points {:?}", g.points.iter().take(6).collect::<Vec<_>>());
        }
    }
}

#[test]
fn review_j_stored() {
    // A 400 x 200 rectangle, fixed and dimensioned, extruded 100.
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Rect { center: [200., 100.], size: [400., 200.] }).unwrap();
    doc.sketch_constrain(s, Constraint::Fix(1)).unwrap();
    doc.sketch_constrain(s, Constraint::Length(1, 400.)).unwrap();
    doc.sketch_constrain(s, Constraint::Length(2, 200.)).unwrap();
    let ex = doc.extrude(s, 100.).unwrap();
    println!("STORED state {:?}", doc.sketch_state(s).map(|x| (x.state, x.freedom)));
    let text = doc.to_json();
    println!("STORED sketch id {s} extrude id {ex}");
    let i = text.find("[400.0, 200.0]").expect("corner 3 in the text");
    for (label, value) in [("5e-7", "[400.0000005, 200.0]"), ("9.9e-7", "[400.00000099, 200.0]"), ("2e-6", "[400.000002, 200.0]")] {
        let edited = format!("{}{}{}", &text[..i], value, &text[i + "[400.0, 200.0]".len()..]);
        open_and_report(&format!("rect corner off by {label} (exact 8,000,000)"), &edited, ex);
    }
    // An arc whose two ends disagree with its centre by 1e-7, as a D profile.
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Path { start: [0., -10.], segments: vec![Segment::Arc { through: [10., 0.], to: [0., 10.] }] }).unwrap();
    let ex = doc.extrude(s, 10.).unwrap();
    let text = doc.to_json();
    println!("STORED arc file sketch: {}", &text[text.find("\"points\"").unwrap()..].chars().take(300).collect::<String>());
    if let Some(i) = text.find("[0.0, 10.0]") {
        let edited = format!("{}{}{}", &text[..i], "[0.0, 10.0000001]", &text[i + "[0.0, 10.0]".len()..]);
        open_and_report("arc end 1e-7 off its radius (exact 500 pi = 1570.796327)", &edited, ex);
    } else { println!("STORED arc: end not found in text"); }
    // A full circle with a diameter, stored radius off by 5e-7.
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 10. }).unwrap();
    doc.sketch_constrain(s, Constraint::Fix(1)).unwrap();
    let d = doc.sketch_constrain(s, Constraint::Diameter(1, 20.));
    let ex = doc.extrude(s, 10.).unwrap();
    let text = doc.to_json();
    println!("STORED circle {d:?} text: {}", &text[text.find("\"curves\"").unwrap()..].chars().take(200).collect::<String>());
    for (label, r) in [("5e-7", "10.0000005"), ("2e-6", "10.000002")] {
        let edited = text.replacen("\"radius\": 10.0", &format!("\"radius\": {r}"), 1);
        open_and_report(&format!("circle radius off by {label} (exact 1000 pi = 3141.592654)"), &edited, ex);
    }
}
