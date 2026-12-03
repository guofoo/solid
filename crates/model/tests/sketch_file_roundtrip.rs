//! Read tracked parts through the same native reader and writer as the window.
use solid_model::{Document, ItemId};
use solid_engine::{Constraint, Outline, Plane};
use std::path::Path;
use std::process::Command;

fn tree(doc: &Document) -> Vec<(ItemId, String, Option<ItemId>)> {
    doc.items().iter().map(|item| (item.id, item.name.clone(), doc.parent_of(item.id))).collect()
}

#[test]
fn every_tracked_part_round_trips() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let list = Command::new("git").arg("-C").arg(&root)
        .args(["ls-files", "-z", "--", "*.solid"]).output().unwrap();
    assert!(list.status.success(), "git ls-files failed: {}", String::from_utf8_lossy(&list.stderr));
    let list = String::from_utf8(list.stdout).unwrap();
    let paths: Vec<_> = list.split_terminator('\0').collect();
    assert!(!paths.is_empty(), "no tracked Solid documents found");
    let mut failures = Vec::new();
    for path in &paths {
        let run = || -> Result<(), String> {
            let text = std::fs::read_to_string(root.join(path)).unwrap();
            let doc = Document::from_json(&text)?;
            let expected_tree = tree(&doc);
            let version = |text: &str| makepad_strict_json::parse_depth(text.trim_start_matches('\u{feff}').as_bytes(), 32).unwrap()
                .get("version").unwrap().as_u64().unwrap();
            let mut saved = doc.save_snapshot().into_document().to_json();
            if !doc.is_modified() && doc.unknown_fields().is_none()
                && !text.contains("\"pattern_previews\"") && version(&text) == version(&saved)
                && saved != text
            {
                return Err("same-version save changed the original bytes".into());
            }
            let cycles = if doc.sketches().next().is_some() { 4 } else { 1 };
            for cycle in 1..=cycles {
                let opened = Document::from_json(&saved)?;
                if tree(&opened) != expected_tree {
                    return Err(format!("tree differs after reopen {cycle}"));
                }
                let next = opened.save_snapshot().into_document().to_json();
                if next != saved {
                    return Err(format!("bytes differ on re-save {cycle}"));
                }
                saved = next;
            }
            Ok(())
        };
        if let Err(error) = run() {
            failures.push(format!("{path}: {error}"));
        }
    }
    assert!(failures.is_empty(), "Checked {} tracked files:\n{}", paths.len(), failures.join("\n"));
}

#[test]
fn the_channel_keeps_the_first_saved_pose_of_its_row() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-02/by-hand-5/channel.solid");
    let text = std::fs::read_to_string(path).unwrap();
    let doc = Document::from_json(&text).unwrap();
    assert!(doc.open_notes().is_empty() && !doc.is_modified());
    let geometry = doc.sketch_geometry(3).unwrap();
    assert_eq!(geometry.points[0], (1, [-9.00000007752565, -116.94999999999655]));
    assert_eq!(geometry.inspect(None).unwrap().points, geometry.points);
    assert_eq!(doc.to_json(), text);
}

#[test]
fn a_same_version_save_and_an_undone_edit_keep_the_original_spelling() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Circle { center: [3., 4.], radius: 5. }).unwrap();
    let radius = doc.sketch_constrain(sketch, Constraint::Radius(1, 5.)).unwrap();
    let text = format!("\u{feff} {}", doc.to_json().replace("\n", "\r\n"));
    let mut open = Document::from_json(&text).unwrap();
    assert_eq!(open.save_snapshot().into_document().to_json(), text);
    open.sketch_set_dimension(sketch, radius, 7.).unwrap();
    let edited = open.to_json();
    assert_ne!(edited, text);
    assert!(open.undo());
    assert_eq!(open.to_json(), text);
    assert!(open.redo());
    assert_eq!(open.to_json(), edited);
}

#[test]
fn a_hand_edited_dimension_repairs_once_and_reports_the_movement() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(sketch, Outline::Circle { center: [3., 4.], radius: 5. }).unwrap();
    doc.sketch_constrain(sketch, Constraint::Radius(1, 5.)).unwrap();
    let text = doc.to_json().replace(r#""value": 5.0"#, r#""value": 10.0"#);
    let open = Document::from_json(&text).unwrap();
    assert!(open.is_modified());
    assert_eq!(open.open_notes(), &["Sketch 1 was adjusted to meet its dimensions. It moved by at most 5 mm"]);
    let corrected = open.save_snapshot().into_document().to_json();
    assert_eq!(open.sketch_geometry(sketch).unwrap().points[0].1, [3., 4.]);
    assert!(corrected.contains(r#""radius": 10.0"#));
    let open = Document::from_json(&corrected).unwrap();
    assert!(!open.is_modified() && open.open_notes().is_empty());
    assert_eq!(open.to_json(), corrected);
}

#[test]
fn a_face_rebuild_and_an_unrelated_sketch_edit_leave_the_free_ear_where_it_was() {
    use solid_engine::{Engine, MeshEngine};
    let source = include_str!("../../../docs/notes/2026-12-03/by-hand-6/clevis-v1.solid");
    let mut doc = Document::from_json(source).unwrap();
    let ear = doc.sketch_geometry(3).unwrap();
    assert_eq!(doc.sketch_state(3).unwrap().freedom, 1);
    let mut engine = MeshEngine::new();
    let before = engine.build(&doc.sketch_plane_query(3).unwrap()).unwrap();
    let base = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(base, Outline::Circle { center: [3., 4.], radius: 5. }).unwrap();
    assert!(doc.set_extrude(2, 16., false));
    let after = engine.build(&doc.sketch_plane_query(3).unwrap()).unwrap();
    assert_eq!(before.sketch_frame, after.sketch_frame);
    assert_eq!(doc.sketch_geometry(3).unwrap(), ear);
    let saved = doc.to_json();
    let opened = Document::from_json(&saved).unwrap();
    assert_eq!(opened.sketch_geometry(3).unwrap(), ear);
    assert_eq!(opened.to_json(), saved);
}

#[test]
fn a_typed_revolve_profile_with_a_diameter_and_a_point_ring_stays_put() {
    let source = include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub.solid");
    let mut doc = Document::from_json(source).unwrap();
    // The original half-profile was typed. Keep the bore's physical value and
    // change its description to a diameter across the revolve axis.
    let profile = 1;
    let ring = doc.sketch_geometry(3).unwrap();
    assert!(doc.sketch_unconstrain(profile, 14));
    let bore = doc.sketch_constrain(profile, Constraint::DiameterToLine(1, 7, 25.)).unwrap();
    let half = doc.sketch_geometry(profile).unwrap();
    assert_eq!(doc.sketch_geometry(3).unwrap(), ring);
    let saved = doc.to_json();
    assert_eq!(doc.sketch_axis_measure(profile, bore), Some(true));
    let loaded = Document::from_json(&saved).unwrap();
    assert_eq!(loaded.sketch_geometry(profile).unwrap(), half);
    assert_eq!(loaded.sketch_geometry(3).unwrap(), ring);
    assert_eq!(loaded.to_json(), saved);
}
