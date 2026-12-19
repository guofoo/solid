//! Sketch state, area and Finish messages recorded on the v0.34.3 window (review AQ).
use super::*;
use solid_model::Document;

const WORDS: &str = include_str!("../../../crates/model/tests/shown-as-tag/words.tsv");

#[test]
fn selecting_and_finishing_a_sketch_keeps_the_tags_words() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let mut faults = Vec::new();
    let mut rows = 0;
    for line in WORDS.lines().filter(|l| !l.starts_with('#')) {
        let mut fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() == 5 && fields[2] == "Empty sketch" {
            fields.push("");
        }
        let [file, name, state, readout, bar, note] = fields[..] else {
            panic!("bad word table row {line}");
        };
        // N-372 changes two area readings that the old tag rounded
        // away. Keep its record intact and check the rectangle products.
        let readout = match file.rsplit('/').next().unwrap() {
            "flat-1000-by-1.1e-7-extruded.solid" => "1 closed outline, area 0.00011 mm2",
            "flat-200-by-1.5e-8-extruded.solid" => "1 closed outline, area 0.000003 mm2",
            _ => readout,
        };
        rows += 1;
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        app.s = State::with_document(Document::from_json(&text).unwrap());
        let item = app.s.doc.items().iter().find(|i| i.name == name).unwrap();
        let id = item.id;
        let said = app.s.measure_readout(item).numbers.unwrap_or_default();
        let panel = app.s.sketch_panel(id).state;

        app.s.set_input_rows(vec![id]);
        app.s.edit_sketch();
        let summary = app.s.finish_sketch();
        app.sketch_status(&mut cx, &summary, Some(id));
        let here = if app.s.doc.item(id).is_some() {
            app.ui.label(&cx, ids!(sketch_status)).text()
        } else {
            String::new()
        };

        // The window can append the build failure after the summary. Empty fields
        // in the record mean the window did not show that label.
        for (what, tag, actual) in [
            ("state", state, panel), ("area", readout, said),
            ("bar", bar, summary), ("note", note, here),
        ] {
            if tag == actual || (tag.is_empty() && what == "area") { continue; }
            if what == "bar" && tag.contains(" failed.") && tag.starts_with(&format!("{actual}. ")) { continue; }
            faults.push(format!("{file}, {name}, {what}: {actual:?}, tag {tag:?}"));
        }
    }
    // gap.solid is omitted. The status bar now shortens its failure to three lines.
    assert_eq!(rows, 61);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
