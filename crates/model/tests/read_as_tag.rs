//! Review AQ's four v0.34.3 saves and the hand-written short line the tag opens.
//! The pinned solver keeps the same pose through opening and building (N-325).
#[path = "support/tag_body.rs"]
mod tag_body;
use solid_model::Document;

struct Entry {
    /// The check on the file's way in.
    check: &'static str,
    /// Where it is on v0.34.3 and where the port judged it at the zero before round 3.
    tag: &'static str,
    port: &'static str,
    /// The file and how the tag's program made it.
    file: &'static str,
    made: &'static str,
    volume: Option<f64>,
}

const FLAT_2500: &str = include_str!("read-as-tag/flat-2500-by-2e-7.solid");
const FLAT_200: &str = include_str!("read-as-tag/flat-200-by-1.5e-8.solid");
const FLAT_1000: &str = include_str!("read-as-tag/flat-1000-by-1.1e-7.solid");
const LOBES: &str = include_str!("read-as-tag/lobes-with-a-spike-5e-10.solid");
/// Hand-written: a 10 mm line stored 0.001 long and a 5e-10 mm line hung from its end. Opening
/// solves the pose (it misses its Length) and carries the short line 0.001 mm with its end. The
/// tag opens it. No file the tag saves reaches this check: a tag's save stores a pose that meets
/// its tolerance, which opening keeps unmoved, and the check reads only ends that moved.
const ENDS: &str = r#"{"format": "solid-document", "version": 26, "units": "mm", "next_id": 2, "items": [{"id": 1, "name": "Sketch 1", "sketch": {"plane": "xy", "datums": [null, null, null], "next_ids": [4, 3, 6], "points": [{"id": 1, "at": [0.0, 0.0]}, {"id": 2, "at": [10.001, 0.0]}, {"id": 3, "at": [10.0010000005, 0.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}], "constraints": [{"id": 1, "type": "fix", "point": 1}, {"id": 2, "type": "horizontal", "curve": 1}, {"id": 3, "number": 1, "type": "length", "curve": 1, "value": 10.0}, {"id": 4, "type": "horizontal", "curve": 2}, {"id": 5, "number": 2, "type": "length", "curve": 2, "value": 5e-10}], "outlines": []}, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [138, 160, 186], "visible": true}]}"#;

fn table() -> Vec<Entry> {
    let corners = "three different corners (Outline::has_three_corners, through validate_stored)";
    vec![
        Entry { check: corners, tag: "sketch.rs:182 (corners different to the bit)", port: "cdf09fb0 sketch.rs:184 (apart beyond the zero)",
            file: FLAT_2500, made: "the tag's window: Line typed 2500 0, 0.0000002 90, 2500 180, 0.0000002 270, Save (review AQ)",
            volume: Some(0.004999999999999999) },
        Entry { check: corners, tag: "sketch.rs:182", port: "cdf09fb0 sketch.rs:184",
            file: FLAT_200, made: "the tag's window: 200 by 0.000000015 (review AQ)",
            volume: Some(2.9999999999999987e-5) },
        Entry { check: corners, tag: "sketch.rs:182", port: "cdf09fb0 sketch.rs:184",
            file: FLAT_1000, made: "the tag's window: 1000 by 0.00000011, beyond the zero (review AQ's control)",
            volume: Some(0.0011) },
        Entry { check: "neighbouring sides that retrace, before the lobe split (Outline::lobes, through validate_stored)",
            tag: "contact.rs:471 (Boundary::retraces, to the bit)", port: "cdf09fb0 contact.rs:472 (retraces_at the zero)",
            file: LOBES, made: "the tag's reader and writer (two lobes touching at (5, 5), wound oppositely, with a spike 5e-10 mm wide; the window cannot place a corner on a corner of the same chain)",
            volume: Some(500.00000005) },
        Entry { check: "a line's two ends one after the opening solve (check_endpoints)",
            tag: "solver.rs:530 (gap within 8 eps of the motion)", port: "cdf09fb0 solver.rs:613 (or within the zero once moved)",
            file: ENDS, made: "hand-written, opened by the tag (no tag save can reach it: see ENDS)",
            volume: None },
    ]
}

#[test]
fn every_file_the_tag_reads_keeps_its_pose_and_builds_as_on_the_tag() {
    let entries = table();
    assert_eq!(entries.len(), 5);
    for entry in entries {
        if let Err(e) = row(&entry) {
            panic!("{} ({}), tag {}, port {}: {e}", entry.check, entry.made, entry.tag, entry.port);
        }
    }
}

fn row(entry: &Entry) -> Result<(), String> {
    let mut d = Document::from_json(entry.file)?;
    let saved = d.to_json();
    if entry.file != ENDS {
        if saved != entry.file { return Err("the sketch is not saved to the tag's own bytes".into()); }
    } else if d.sketch_geometry(1).unwrap().points != [(1, [0.0, 0.0]), (2, [10.0, 0.0]), (3, [10.0000000005, 0.0])] {
        return Err(format!("not the pose the tag opens it at: {:?}", d.sketch_geometry(1).unwrap().points));
    }
    if Document::from_json(&saved)?.to_json() != saved { return Err("the second save differs".into()); }
    match (d.extrude(1, 10.), entry.volume) {
        (None, None) => Ok(()),
        (Some(id), Some(want)) => {
            let volume = tag_body::final_body(&d, id)?.volume;
            if (volume - want).abs() < 1e-9 * want { return Ok(()); }
            Err(format!("built {volume:?} mm3, expected {want:?}"))
        }
        (id, want) => Err(format!("Extrude returned {id:?}, tag volume {want:?}")),
    }
}
