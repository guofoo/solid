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

#[test]
fn every_construction_word_survives_the_bar() {
    use solid_engine::{Outline, Plane};
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let mut target = UiCheckTarget::new(&mut cx);
    let (mut count, mut wrong) = (0, 0);
    for length in [20, 56, 72, 118, 150] {
        let source = format!("B{}4321", "W".repeat(length - 5));
        let name = format!("P{}1234", "W".repeat(length - 5));
        let mut checks = vec![];
        for (angle, side) in [(359.9999996, "stops short"), (360., "full circle")] {
            for (route, words) in State::sweep_receipts(&name, &source, angle) {
                let number = if route != "repeat" {
                    "360 degrees"
                } else if angle == 360. {
                    "1 copy"
                } else {
                    "2 copies"
                };
                checks.push((route, words, number, side));
            }
        }
        let mut doc = Document::new();
        let mut rect = |x| {
            let id = doc.add_sketch(Plane::Xy);
            doc.sketch_add(
                id,
                Outline::Rect {
                    center: [x, 10.],
                    size: [4., 5.],
                },
            )
            .unwrap();
            id
        };
        let a = rect(12.);
        let b = rect(24.);
        let turn = doc.revolve(a, 90.).unwrap();
        let boss = doc.extrude(b, 10.).unwrap();
        let cone = doc.add(ShapeKind::Cone);
        for (id, index, typed, number, side) in [
            (turn, 0, "359.9999996", "Angle 360 degrees", "partial turn"),
            (turn, 0, "360", "Angle 360 degrees", "full turn"),
            (boss, 1, "0.0000009", "Draft 0 degrees", "positive draft"),
            (boss, 1, "-0.0000009", "Draft 0 degrees", "negative draft"),
            (boss, 1, "0", "Draft 0 degrees", "no draft"),
            (cone, 1, "0", "Top radius 0 mm", "pointed"),
            (cone, 0, "10", "Radius 10 mm", "pointed"),
            (cone, 1, "0.0000009", "Top radius 0 mm", "flat top"),
            (cone, 0, "10", "Radius 10 mm", "flat top"),
            (cone, 1, "9.9999996", "Top radius 10 mm", "narrows"),
            (cone, 1, "10", "Top radius 10 mm", "cylindrical"),
            (cone, 1, "10.0000004", "Top radius 10 mm", "widens"),
            (cone, 0, "10.0000004", "Radius 10 mm", "cylindrical"),
            (cone, 0, "10", "Radius 10 mm", "widens"),
            (cone, 0, "10.00000049", "Radius 10 mm", "narrows"),
        ] {
            if id == cone && index == 1 {
                doc.set_shape(
                    cone,
                    Shape::Cone {
                        radius: 10.,
                        top_radius: 2.,
                        height: 20.,
                    },
                );
            }
            doc.rename(id, &name);
            let words = crate::fields::apply_field(&mut doc, id, Field::Size(index), typed);
            checks.push(("size", words, number, side));
        }
        for (route, words, number, side) in checks {
            assert!(
                words.contains(number) && words.contains(&format!("({side})")),
                "{route} {number} {side}: {words}"
            );
            app.status(&mut cx, &words);
            for width in [483, 600, 760, 1320] {
                let bar = draw(&mut app, &mut cx, &mut target, width);
                if width == 483 && length == 150 {
                    eprintln!("FITTED {route} {bar}");
                }
                count += 1;
                if !bar.contains(number) || !bar.contains(&format!("({side})")) {
                    eprintln!("CUT {length} {width} {route} {bar}");
                    wrong += 1;
                }
            }
        }
    }
    eprintln!("construction {count} cells {wrong} faults");
    assert_eq!(wrong, 0);
}
