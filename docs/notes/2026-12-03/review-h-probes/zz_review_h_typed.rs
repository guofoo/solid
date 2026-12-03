//! Review H throw-away: typed outlines.
use super::*;
use solid_engine::{Constraint, Plane};
use solid_model::{Document, ItemId};

fn report(doc: &Document, sk: ItemId, label: &str) {
    let g = doc.sketch_geometry(sk).unwrap();
    let st = doc.sketch_state(sk);
    let dims: Vec<_> = g.constraints.iter().filter(|(_, c)| c.dimension_value().is_some()).map(|(_, c)| *c).collect();
    let rel: Vec<_> = g.constraints.iter().filter(|(_, c)| c.dimension_value().is_none()).map(|(_, c)| *c).collect();
    eprintln!("{label}: outlines={} freedom={:?} state={:?} redundant={:?}\n   dims={dims:?}\n   relations={rel:?}",
        doc.profile_of(sk).map(|p| p.outlines.len()).unwrap_or(0), st.map(|s| s.freedom), st.map(|s| format!("{:?}", s.state)), st.map(|s| s.redundant.clone()));
}

fn chain(entries: &[&str]) -> (Document, ItemId, String) {
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.click([0., 0.], 0.1);
    let mut effect = Effect::Preview;
    for e in entries { effect = d.typed(e); }
    if matches!(effect, Effect::Preview) { effect = d.escape(); }
    let msg = d.commit(&mut doc, sk, effect);
    (doc, sk, msg)
}

#[test]
fn review_h_typed_outlines() {
    let close = format!("{} {}", 1000f64.sqrt(), (-30f64).atan2(10.).to_degrees());
    let miss = format!("{} {}", 1000f64.sqrt() - 0.001, (-30f64).atan2(10.).to_degrees());
    for (label, entries) in [
        ("exact closure with an oblique leg", vec!["40 0", "30 90", "50 180", close.as_str()]),
        ("misses by 0.001", vec!["40 0", "30 90", "50 180", miss.as_str()]),
        ("two oblique legs then close", vec!["40 0", "30 120", &format!("{} {}", (25f64.powi(2) + (30. * 0.8660254037844386f64).powi(2)).sqrt(), 0.)]),
        ("triangle 3-4-5", vec!["30 0", "40 90", "50 233.13010235415598"]),
    ] {
        let (mut doc, sk, msg) = chain(&entries);
        eprintln!("--- {label}: {msg}");
        report(&doc, sk, "  typed");
        let g = doc.sketch_geometry(sk).unwrap();
        let lengths: Vec<_> = g.constraints.iter().filter_map(|&(id, c)| match c { Constraint::Length(_, v) => Some((id, v)), _ => None }).collect();
        for (id, v) in lengths {
            let r = doc.sketch_set_dimension(sk, id, v + 5.);
            eprintln!("   length {v} -> {}: {:?}", v + 5., r.as_ref().map(|_| ()).map_err(|e| e.chars().take(200).collect::<String>()));
            if r.is_ok() { report(&doc, sk, "     after"); doc.undo(); }
        }
        let angles: Vec<_> = g.constraints.iter().filter_map(|&(id, c)| match c { Constraint::Angle(_, _, v) => Some((id, v)), _ => None }).collect();
        for (id, v) in angles {
            let r = doc.sketch_set_dimension(sk, id, v + 10.);
            eprintln!("   angle {v} -> {}: {:?}", v + 10., r.as_ref().map(|_| ()).map_err(|e| e.chars().take(200).collect::<String>()));
            if r.is_ok() { report(&doc, sk, "     after"); doc.undo(); }
        }
    }
    // A chain continued from an existing line's end.
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    doc.sketch_add_path(sk, [-10., 0.], &[Segment::Line { to: [0., 0.] }], &[]).unwrap();
    let start = doc.sketch_geometry(sk).unwrap().curves[0].1.ends().unwrap().1;
    let mut d = Drawing::default();
    d.place([0., 0.], 0.1, Placement { point: Some(start), free: false });
    for e in ["20 90", "10 0", "20 -90"] { d.typed(e); }
    let eff = d.escape();
    eprintln!("--- continued chain: {}", d.commit(&mut doc, sk, eff));
    report(&doc, sk, "  continued");
}
