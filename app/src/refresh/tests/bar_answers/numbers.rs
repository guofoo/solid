//! N-396. Read the live placement after the display has resolved the support.
//! The numbers in the saved file need not equal that frame bit for bit.
use super::*;

fn placement(app: &App, cx: &Cx) -> [String; 6] {
    [ids!(pos_x), ids!(pos_y), ids!(pos_z), ids!(rot_x), ids!(rot_y), ids!(rot_z)]
        .map(|path| app.ui.text_input(cx, path).text())
}

#[test]
fn placement_from_documents() {
    const TURNED: &str = include_str!("turned.solid.unchecked");
    const KNOB: &str = include_str!("../../../../../crates/model/tests/digits/knob.solid");
    const SAMPLE: &str = include_str!("../../../../../samples/bracket.solid");
    let mut faults = vec![];
    for (source, row, expected) in [
        (SAMPLE, "Sketch 2", ["0", "10", "0", "0", "0", "0"]),
        (KNOB, "D sketch", ["0", "0", "0", "180", "0", "0"]),
        (TURNED, "Sketch 1", ["10.34909", "3.458193", "3.009075", "37", "0", "30"]),
        // Face of copy 3 of the Linear Pattern.
        (TURNED, "Sketch 2", ["24.846916", "-43.036121", "-37.446988", "46.240038", "-33.565165", "0"]),
        (BOX, "Cylinder 1", ["81.34118", "20", "0", "0", "0", "0"]),
    ] {
        let (mut cx, mut app) = orders::opened_as_saved(source);
        round(&mut app, &mut cx);
        if row == "Cylinder 1" {
            click(&mut app, &mut cx, 1, false, false, 1);
            for (field, value) in [(Field::Position(0), "12.3456789"), (Field::Rotation(0), "37"), (Field::Rotation(2), "30")] {
                type_field(&mut app, &mut cx, field, value, true);
                round(&mut app, &mut cx);
            }
            press(&mut app, &mut cx, ids!(add_cylinder));
            round(&mut app, &mut cx);
        }
        let id = app.s.doc.items().iter().find(|i| i.name == row).unwrap().id;
        let before = app.s.doc.to_json();
        click(&mut app, &mut cx, id, false, false, 1);
        round(&mut app, &mut cx);
        let got = placement(&app, &cx);
        eprintln!("{row} {got:?}");
        for i in 0..6 {
            if got[i] != expected[i] {
                faults.push(format!("{row} component {i}: {} expected {}", got[i], expected[i]));
            }
        }
        assert_eq!(before, app.s.doc.to_json());
    }
    assert!(faults.is_empty(), "{} of 30: {faults:#?}", faults.len());
}

#[test]
fn conversions_beside_the_receipt() {
    use Field::*;
    let (mut cx, mut app) = orders::opened_as_saved(BOX);
    round(&mut app, &mut cx);
    click(&mut app, &mut cx, 1, false, false, 1);
    let mut faults = vec![];
    for (field, typed, expected, label, unit) in [
        (Size(0), "0.3in", "7.62", "Width", "mm"),
        (Size(2), "0.7 in", "17.78", "Depth", "mm"),
        (Size(1), "0.1+0.2", "0.3", "Height", "mm"),
        (Size(0), "1in/3", "8.466667", "Width", "mm"),
        (Rotation(0), "1rad", "57.29578", "Rotation X", "degrees"),
        (Position(0), "12.3456789", "12.345679", "Position X", "mm"),
        (Position(0), "0.000001", "0.000001", "Position X", "mm"),
        (Position(0), "0.0000009", "0", "Position X", "mm"),
    ] {
        type_field(&mut app, &mut cx, field, typed, true);
        round(&mut app, &mut cx);
        let (key, _, panel) = app.s.shown_fields.iter().find(|(_, f, _)| *f == field).unwrap();
        let value = app.ui.text_input(&cx, &[*key]).text();
        let receipt = app.status_text();
        eprintln!("{typed}: {value} {receipt}");
        if panel != expected || value != expected || receipt != format!("{label} {expected} {unit}") {
            faults.push(format!("{typed}: {panel}, {value}, {receipt}, expected {expected}"));
        }
        use crate::refresh::tests::field_numbers::intent::{type_and_leave, Leave};
        let before = app.s.doc.to_json();
        let key = *key;
        type_and_leave(&mut app, &mut cx, key, &[], Leave::Return);
        round(&mut app, &mut cx);
        assert_eq!(before, app.s.doc.to_json());
        type_and_leave(&mut app, &mut cx, key, &[&value], Leave::Return);
        round(&mut app, &mut cx);
        let item = app.s.doc.item(1).unwrap();
        let stored = match field {
            Size(i) => item.shape().unwrap().params()[i].1,
            Position(i) => item.position[i],
            Rotation(i) => item.rotation[i],
            _ => unreachable!(),
        };
        assert_eq!(stored, expected.parse::<f64>().unwrap(), "{typed}");
    }
    assert!(faults.is_empty(), "{} of 8: {faults:#?}", faults.len());
}
