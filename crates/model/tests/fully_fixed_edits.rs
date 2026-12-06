//! Review J captured these poses from every driving dimension of the fully fixed tracked sketches.
use solid_engine::SketchState;
use solid_model::Document;
use std::path::Path;

const MAIN_12_MINUS: &str = "Refused: the constraints cannot all hold. Conflicts with Angle 1 = 0°, Angle 5 = 162°, Parallel: Line 5, Line 1.";

/// Kept faults (G5; review Z2, finding 1): rows whose sentence on this build names a relation
/// that plays no part in the conflict, with `main`'s sentence. The fixture holds the present
/// sentence; a listed row that says `main`'s again fails, so the list is emptied when the
/// conflict's naming is repaired (N-126: the filter's round), not forgotten. Why each present
/// sentence is false: Angle 1 = 0°, Angle 5 = 162° and Parallel: Line 5, Line 1 cannot all hold,
/// and with any one of them left out the other two can, so Length 7 = 3 mm plays no part.
const KEPT_FAULTS: [(&str, &str, &str); 3] = [
    ("docs/notes/2026-12-02/by-hand-5/channel-changed.solid", "1\t12-", MAIN_12_MINUS),
    ("docs/notes/2026-12-02/by-hand-5/channel-touching-slots.solid", "1\t12-", MAIN_12_MINUS),
    ("docs/notes/2026-12-02/by-hand-5/channel-v1.solid", "1\t12-", MAIN_12_MINUS),
];

#[test]
fn fully_fixed_edits_match_review_j_baseline() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut path = "";
    let mut text = String::new();
    let mut checked = 0;
    let mut refused = 0;
    let mut kept = 0;
    for row in include_str!("fixtures/fully-fixed-edits.tsv").lines().skip(1) {
        if let Some(file) = row.strip_prefix('@') {
            path = file;
            text = std::fs::read_to_string(root.join(path)).unwrap();
            continue;
        }
        let [sketch, edit, expected] = row.split('\t').collect::<Vec<_>>()[..] else { panic!("{row}") };
        let sketch = sketch.parse().unwrap();
        let (driver, sign) = edit.split_at(edit.len() - 1);
        let driver = driver.parse().unwrap();
        let scale = if sign == "+" { 1.1 } else { 0.9 };
        let mut doc = Document::from_json(&text).unwrap();
        assert_eq!(doc.sketch_state(sketch).unwrap().state, SketchState::Full, "{path}, sketch {sketch}");
        let geometry = doc.sketch_geometry(sketch).unwrap();
        let value = geometry.constraints.iter().find(|(id, _)| *id == driver).unwrap().1.dimension_value().unwrap();
        let actual = doc.sketch_set_dimension(sketch, driver, scale * value);
        let label = || format!("{path}, sketch {sketch}, dimension {edit}");
        if let Some(reason) = expected.strip_prefix('!') {
            if let Some((_, _, main)) = KEPT_FAULTS.iter().find(|(file, key, _)| *file == path && *key == format!("{sketch}\t{edit}")) {
                kept += 1;
                assert_ne!(actual.as_ref().err().map(String::as_str), Some(*main), "{}: a kept fault says main's sentence again; take it off KEPT_FAULTS and restore main's row", label());
            }
            assert_eq!(actual, Err(reason.to_owned()), "{}", label());
            refused += 1;
        } else {
            actual.unwrap_or_else(|e| panic!("{}: {e}", label()));
            let mut points = doc.sketch_geometry(sketch).unwrap().points;
            points.sort_by_key(|p| p.0);
            let recorded: Vec<_> = expected.split_ascii_whitespace().map(|x| x.parse::<f64>().unwrap()).collect();
            assert_eq!(points.len() * 2, recorded.len(), "{}", label());
            for ((id, [x, y]), pair) in points.into_iter().zip(recorded.chunks_exact(2)) {
                assert!((x - pair[0]).hypot(y - pair[1]) <= 1e-6,
                    "{} point {id}: [{x}, {y}] vs {pair:?}", label());
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 2384);
    // Two previously refused channel edits now have verified poses.
    assert_eq!(refused, 262);
    assert_eq!(kept, KEPT_FAULTS.len(), "every kept fault is a row of the table");
}

/// The judge of a conflict's sentence (G5): the named relations, with the edited value, cannot all
/// hold on their own; with any one of them left out, the rest can. Unnamed rows (the datums, the
/// part's held edges) stay in.
fn minimal(doc: &Document, sketch: u64, driver: u32, scale: f64, names: &[&str]) -> bool {
    use solid_engine::Constraint::*;
    let solid_model::Kind::Sketch(s) = &doc.item(sketch).unwrap().kind else { panic!("not a sketch") };
    let mut g = s.geometry();
    s.hold_part(&mut g);
    for (id, c) in &mut g.constraints {
        if *id == driver {
            match c {
                Length(_, v) | Distance(_, _, v) | DistanceToLine(_, _, v) | DiameterToLine(_, _, v) | Radius(_, v) | Diameter(_, v) | Angle(_, _, v) => *v *= scale,
                _ => panic!("not a dimension"),
            }
        }
    }
    let named: Vec<(u32, String)> = g.constraints.iter().filter_map(|(id, _)| doc.sketch_constraint_name(sketch, *id).map(|n| (*id, n))).collect();
    let ids: Vec<u32> = names.iter().map(|n| named.iter()
        .find(|(_, m)| m == n || m.starts_with(&format!("{n} =")) || m.starts_with(&format!("{n}:")))
        .unwrap_or_else(|| panic!("no {n}")).0).collect();
    let holds = |keep: &[u32]| {
        let mut h = g.clone();
        h.constraints.retain(|(id, _)| keep.contains(id) || !named.iter().any(|(k, _)| k == id));
        h.solve_in_place(None).is_ok()
    };
    !holds(&ids) && (0..ids.len()).all(|i| holds(&ids.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, &k)| k).collect::<Vec<_>>()))
}

/// The six rows of the channel's Angle 5 (relation 12) that differ from main's (G5), judged: at
/// +10% the present sentence is true and main's was not (Angles 2, 6 and 8 play no part); at -10%
/// the present sentence is false (Length 7 plays no part: KEPT_FAULTS) and main's is true.
#[test]
fn the_channels_angle_5_sentences_are_judged() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let parallel = "Parallel: Line 5, Line 1";
    for (file, _, _) in KEPT_FAULTS {
        let doc = Document::from_json(&std::fs::read_to_string(root.join(file)).unwrap()).unwrap();
        assert!(minimal(&doc, 1, 12, 1.1, &["Angle 1", "Angle 5", parallel]), "{file} 12+: the present sentence");
        assert!(!minimal(&doc, 1, 12, 1.1, &["Angle 1", "Angle 2", "Angle 5", "Angle 6", "Angle 8", parallel]), "{file} 12+: main's");
        assert!(!minimal(&doc, 1, 12, 0.9, &["Angle 1", "Angle 5", "Length 7", parallel]), "{file} 12-: the present sentence");
        assert!(minimal(&doc, 1, 12, 0.9, &["Angle 1", "Angle 5", parallel]), "{file} 12-: main's");
    }
}
