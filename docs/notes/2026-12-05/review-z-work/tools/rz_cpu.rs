//! Reviewer Z: the solve stage per edit on the largest tracked sketch (channel.solid, sketch 3).
use solid_model::Document;
#[test]
fn rz_cpu() {
    let text = std::fs::read_to_string(std::env::var("RZ_FILE").unwrap()).unwrap();
    let k: usize = std::env::var("RZ_K").unwrap().parse().unwrap();
    let mut doc = Document::from_json(&text).unwrap();
    let s = 3;
    let g = doc.sketch_geometry(s).unwrap();
    let dim = g.constraints.iter().find(|(_, c)| matches!(c, solid_engine::Constraint::Length(..))).unwrap();
    let (id, v) = (dim.0, dim.1.dimension_value().unwrap());
    let mut ok = 0;
    for i in 0..k {
        let value = if i % 2 == 0 { v * 1.01 } else { v };
        if doc.sketch_set_dimension(s, id, value).is_ok() { ok += 1; }
    }
    //HEAD let solved = doc.sketch_geometry(s).unwrap().inspect(None).unwrap(); println!("settled {:?}", solved.settled);
    println!("dimension {id} = {v}; {ok} of {k} edits taken; rows {}", g.constraints.len());
}
