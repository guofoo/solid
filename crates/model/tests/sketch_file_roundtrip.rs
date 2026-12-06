//! Read tracked parts through the same native reader and writer as the window.
use solid_model::{Document, ItemId, Kind};
use solid_engine::{Constraint, Outline, Plane};
use std::path::Path;
use std::process::Command;

#[path = "support/temp_place.rs"]
mod temp_place;
#[path = "old_files/mod.rs"]
mod old_files;

/// The old files' sketches whose opened pose is not at the floor: solving on from the
/// adapter's stop at 1e-15 relative did not converge in its three rounds of 100 steps
/// (NotConverged), or would move a number by more than the tolerance (MovedTooFar), so the
/// first pose, made one, stands (N-119, ruling 3). `lever-trim-refused` is one_pose.rs's.
const KEPT_FIRST_POSE: &[&str] = &[
    "docs/notes/2026-12-02/by-hand-5/channel-changed.solid item 3 NotConverged",
    "docs/notes/2026-12-02/by-hand-5/channel-v1.solid item 3 NotConverged",
    "docs/notes/2026-12-02/by-hand-5/channel.solid item 3 NotConverged",
    "docs/notes/2026-12-04/by-hand-9/parts/lever-trim-refused.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/arc-lines/coincident-arc-line.solid item 1 MovedTooFar",
    "docs/notes/2026-12-05/review-t-work/arc-lines/tied-arc-line.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/coarcs/offset-support.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/four-trim-extrude.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/four-trim-main-saved.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/four-trim-main.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/four-trim-replay-saved.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/four-trim-replay.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/lever.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/main-snapshot.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/old-body-window-main-saved.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/old-body-window-main.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/old-body/tangent-extruded.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/old/end-on-circle.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/old/two-arc-chain.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/resized-extrude.solid item 1 NotConverged",
    "docs/notes/2026-12-05/review-t-work/two-cuts.solid item 1 NotConverged",
];

/// An old file, opened and saved: every pose number moves by less than 0.000001 mm from what
/// `main` saved; nothing else differs from `main`'s save; the freedoms and lists are `main`'s;
/// the pose opened is the pose a solve of it settles to, at the floor; a second open and save
/// writes the first save's bytes. Returns the largest move; a sketch not at the floor is added
/// to `kept`.
fn old_file_round_trips(path: &str, text: &str, kept: &mut Vec<String>) -> Result<f64, String> {
    use solid_engine::{Curve, SettleOutcome};
    let Some(record) = include_str!("old_files.txt").lines().find(|l| l.split('\t').next() == Some(path)) else {
        return held_to_own_text(path, text, |text| Ok(Document::from_json(text)?.save_snapshot().into_document().to_json()));
    };
    let mut fields = record.split('\t').skip(1);
    let (hash, moved, lists) = (fields.next().unwrap(), fields.next().unwrap(), fields.next().unwrap_or(""));
    let doc = Document::from_json(text)?;
    let saved = doc.save_snapshot().into_document().to_json();
    let (masked, pose) = old_files::split(&saved);
    if format!("{:016x}", old_files::hash(&masked)) != hash {
        return Err("the save differs from main's other than in its sketches' pose numbers".into());
    }
    let mut was = old_files::split(text).1;
    for entry in moved.split(',').filter(|e| !e.is_empty()) {
        let (key, value) = entry.split_once('=').unwrap();
        let k: Vec<&str> = key.split('/').collect();
        was.insert((k[0].parse().unwrap(), k[1].chars().next().unwrap(), k[2].parse().unwrap(), k[3].parse().unwrap()), value.parse().unwrap());
    }
    if pose.keys().ne(was.keys()) { return Err("the save's pose numbers are not main's".into()); }
    let largest = pose.iter().map(|(k, v)| (v - was[k]).abs()).fold(0., f64::max);
    if largest >= 1e-6 { return Err(format!("a pose number moved by {largest:e}")); }
    let now = old_files::lists(&doc);
    if now != lists { return Err(format!("the lists changed: {now} (main: {lists})")); }
    for item in doc.items() {
        if item.is_body() { continue; }
        let Some(g) = doc.sketch_geometry(item.id) else { continue };
        // The window's own inspection of the opened pose, with the part's references held.
        let Some(solved) = doc.sketch_state(item.id) else { continue };
        let radii: Vec<_> = g.curves.iter().filter_map(|&(id, c)| match c { Curve::Circle { radius, .. } => Some((id, radius)), _ => None }).collect();
        if g.points.iter().any(|p| !solved.points.contains(p)) || radii.iter().any(|r| !solved.radii.contains(r)) {
            return Err(format!("item {}: the pose opened is not the pose a solve settles it to", item.id));
        }
        let settled = settle_outcome(&doc, item.id);
        if let Some(settled) = settled.filter(|s| *s != SettleOutcome::Floor(0)) { kept.push(format!("{path} item {} {:?}", item.id, settled)); }
    }
    let again = Document::from_json(&saved)?.save_snapshot().into_document().to_json();
    if again != saved { return Err("a second open and save changed the bytes".into()); }
    Ok(largest)
}

/// A note added after the record (N-122: adding a note breaks nothing) is held against its own
/// text: saved (by `save`), its text with the sketch pose numbers masked is its own so masked;
/// each pose number is within 0.000001 mm of its own; a second save writes the first's bytes. A
/// sketch that keeps its first pose is printed, not failed. Returns the largest move.
fn held_to_own_text(path: &str, text: &str, save: impl Fn(&str) -> Result<String, String>) -> Result<f64, String> {
    let saved = save(text)?;
    let ((masked, pose), (own, was)) = (old_files::split(&saved), old_files::split(text));
    // The text other than pose numbers is held to its own only where main holds a file to its own
    // bytes: unmodified by opening, nothing unknown, no pattern previews, saved at the version it
    // was written in (main's every_tracked_part_round_trips). A file of an older version, or one
    // that opening changes, is held, as on main, to a save that reopens as itself, and here also
    // to its pose numbers where the save keeps them.
    let version = |text: &str| makepad_strict_json::parse_depth(text.trim_start_matches('\u{feff}').as_bytes(), 32).unwrap()
        .get("version").unwrap().as_u64().unwrap();
    let opened = Document::from_json(text)?;
    if opened.is_modified() || opened.unknown_fields().is_some() || text.contains("\"pattern_previews\"") || version(text) != version(&saved) {
        let largest = if pose.keys().eq(was.keys()) { pose.iter().map(|(k, v)| (v - was[k]).abs()).fold(0., f64::max) } else { 0. };
        if largest >= 1e-6 { return Err(format!("not in old_files.txt, and a pose number moved by {largest:e}")); }
        if save(&saved)? != saved { return Err("a second open and save changed the bytes".into()); }
        return Ok(largest);
    }
    if masked != own { return Err("not in old_files.txt, and its save differs from its own text other than in its sketches' pose numbers".into()); }
    if pose.keys().ne(was.keys()) { return Err("not in old_files.txt, and its save's pose numbers are not its own".into()); }
    let largest = pose.iter().map(|(k, v)| (v - was[k]).abs()).fold(0., f64::max);
    if largest >= 1e-6 { return Err(format!("not in old_files.txt, and a pose number moved by {largest:e}")); }
    if save(&saved)? != saved { return Err("a second open and save changed the bytes".into()); }
    let doc = Document::from_json(text)?;
    for item in doc.items() {
        if doc.sketch_state(item.id).is_none() { continue; }
        if let Some(s) = settle_outcome(&doc, item.id).filter(|s| !matches!(s, solid_engine::SettleOutcome::Floor(_))) {
            println!("{path} item {} keeps its first pose ({:?})", item.id, s);
        }
    }
    Ok(largest)
}

/// What a settle of the pose as it stands answers (N-119), with the part's references held as
/// the window holds them. A solve that stores nothing settles nothing (G1), so the outcome is
/// asked of the stored pose itself.
fn settle_outcome(doc: &Document, item: ItemId) -> Option<solid_engine::SettleOutcome> {
    let Kind::Sketch(s) = &doc.item(item)?.kind else { return None };
    let mut g = s.geometry();
    s.hold_part(&mut g);
    Some(g.settle_to_store(&[]))
}

#[test]
fn a_note_added_after_the_record_is_held_to_its_own_text() {
    let source = "docs/notes/2026-12-02/by-hand-5/channel.solid";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(source)).unwrap();
    assert!(include_str!("old_files.txt").lines().any(|l| l.starts_with(source)), "a recorded old file");
    let place = temp_place::TempPlace::new("note-added");
    let save = |text: &str| Ok(Document::from_json(text)?.save_snapshot().into_document().to_json());
    let round = |name: &str, text: &str| {
        std::fs::write(place.join(name), text).unwrap();
        let path = format!("docs/notes/later/{name}");
        let mut kept = Vec::new();
        old_file_round_trips(&path, &std::fs::read_to_string(place.join(name)).unwrap(), &mut kept)
    };
    // A copy under a new name, with no line in the record, passes.
    assert!(round("channel-copy.solid", &text).is_ok(), "{:?}", round("channel-copy.solid", &text));
    // One pose number moved by 2e-6 in the copy: opening repairs it, the save moves it back by
    // more than the tolerance, and that fails.
    let moved = text.replacen("\"at\": [-75.0, 25.0]", "\"at\": [-75.000002, 25.0]", 1);
    assert_ne!(moved, text);
    let error = round("channel-moved.solid", &moved).unwrap_err();
    assert!(error.contains("moved by"), "{error}");
    // One relation changed after the save: the save differs in more than pose numbers.
    std::fs::write(place.join("channel-relation.solid"), &text).unwrap();
    let copy = std::fs::read_to_string(place.join("channel-relation.solid")).unwrap();
    let error = held_to_own_text("docs/notes/later/channel-relation.solid", &copy, |text| {
        save(text).map(|saved| saved.replacen("\"value\": 15.0", "\"value\": 16.0", 1))
    }).unwrap_err();
    assert!(error.contains("other than in its sketches' pose numbers"), "{error}");
    assert!(held_to_own_text("docs/notes/later/channel-relation.solid", &copy, save).is_ok());
}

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
    let (mut product, mut old, mut largest, mut kept) = (0, 0, (0f64, String::new()), Vec::new());
    for path in &paths {
        if old_files::is_old(path) {
            old += 1;
            match old_file_round_trips(path, &std::fs::read_to_string(root.join(path)).unwrap(), &mut kept) {
                Ok(moved) => {
                    if moved > largest.0 { largest = (moved, path.to_string()) }
                    // A moving cell moves, and by no more than its record (G6).
                    if let Some(most) = old_files::moving_cell(path) {
                        println!("moving cell {path}: largest move {moved:e}");
                        if moved == 0. || moved > most { failures.push(format!("{path}: a listed moving cell moves by {moved:e} (listed: {most:e})")); }
                    }
                }
                Err(error) => failures.push(format!("{path}: {error}")),
            }
            continue;
        }
        product += 1;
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
    println!("{product} product files saved to their own bytes; {old} old files held to main's save, largest move {:e} ({}); {} sketches keep their first pose; {} files failed", largest.0, largest.1, kept.len(), failures.len());
    for failure in &failures { println!("{failure}"); }
    assert_eq!(kept, KEPT_FIRST_POSE, "the old files' sketches whose opened pose is not at the floor");
    assert!(failures.is_empty(), "Checked {} tracked files ({} failed):\n{}", paths.len(), failures.len(), failures.join("\n"));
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
    // An old file (N-122): opening settles its other sketches by less than the tolerance
    // (N-119), so the save is the file's own text but for those numbers.
    let (saved, moved) = old_files::split(&doc.to_json());
    let (stored, was) = old_files::split(&text);
    assert_eq!(saved, stored);
    assert!(moved.iter().all(|(k, v)| (v - was[k]).abs() < 1e-6));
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
