//! Eight extrusions saved on the v0.34.3 window by review AQ. Keep the original
//! bytes, the display worker's result and the hand figures (N-304, N-325).
#[path = "support/tag_body.rs"]
mod tag_body;
use solid_model::Document;

struct Row {
    /// The check, where it is on v0.34.3, and where the port judged the build at the zero.
    check: &'static str,
    tag: &'static str,
    port: &'static str,
    /// The file and how the tag's window made it.
    file: &'static str,
    made: &'static str,
    /// The tag's answer for Extrude 1.
    answer: Answer,
    /// The volume by hand, for the whole-size parts.
    hand: Option<f64>,
    /// The tag warns about the overlap in f1c alone (shown-as-tag/words.tsv).
    hint: Option<&'static str>,
}

/// The display worker's final answer, as the tag's window shows it.
#[derive(Debug)]
enum Answer {
    /// Approximate, in these words, this volume (mm3).
    Approximate(f64, &'static str),
    /// Failed, in these words.
    Failed(&'static str),
}
use Answer::*;

const TOLERANCE: &str = "a sketch detail is smaller than the exact surface tolerance";
const OVERLAP: &str = "Two sides of the outline overlap";

fn table() -> Vec<Row> {
    let retraces = "two sides of one outline on each other (Outline::retraces)";
    let corners = "three different corners (Outline::has_three_corners, in Outline::shape)";
    vec![
        Row { check: retraces, tag: "sketch.rs:240 (Boundary::retraces, to the bit)", port: "e579e635 sketch.rs:265 (retraces_at the zero, 1.5e-9 on 15)",
            file: include_str!("builds-as-tag/tab-500.solid"),
            made: "review AQ, the tag's window from blank: Line from the origin, 10 0, 2 90, 5 0, 0.0000000005 90, 5 180, 2.9999999995 90, 10 180, 5 270, Finish Sketch, Extrude 10, Save",
            answer: Approximate(500.0000000625, TOLERANCE), hand: Some(10. * (10. * 5. + 5. * 5e-10)), hint: None },
        Row { check: retraces, tag: "sketch.rs:240", port: "e579e635 sketch.rs:265",
            file: include_str!("builds-as-tag/tab-15000.solid"),
            made: "review AQ, the tag's window: 50 0, 20 90, 10 0, 0.000000005 90, 10 180, 9.999999995 90, 50 180, 30 270, Extrude 10",
            answer: Approximate(15000.000003, TOLERANCE), hand: Some(10. * (50. * 30. + 10. * 5e-9)), hint: None },
        Row { check: retraces, tag: "sketch.rs:240", port: "e579e635 sketch.rs:265",
            file: include_str!("builds-as-tag/notch-6000.solid"),
            made: "review AQ, the tag's window: 30 0, 10 90, 10 180, 0.000000002 90, 10 0, 9.999999998 90, 30 180, 20 270, Extrude 10",
            answer: Approximate(6000.000000399999, TOLERANCE), hand: Some(10. * (30. * 20. - 10. * 2e-9)), hint: None },
        Row { check: corners, tag: "sketch.rs:182 (corners different to the bit)", port: "e579e635 sketch.rs:185 (apart beyond the zero)",
            file: include_str!("builds-as-tag/flat-2500-by-2e-7-extruded.solid"),
            made: "review AQ's flat0 (the tag's window: 2500 0, 0.0000002 90, 2500 180, 0.0000002 270), opened in the tag's window, Sketch 1, Extrude, Save",
            answer: Approximate(0.004999999999999999, TOLERANCE), hand: None, hint: None },
        Row { check: corners, tag: "sketch.rs:182", port: "e579e635 sketch.rs:185",
            file: include_str!("builds-as-tag/flat-200-by-1.5e-8-extruded.solid"),
            made: "review AQ's flat1 (200 by 0.000000015), opened in the tag's window, Sketch 1, Extrude, Save",
            answer: Approximate(2.9999999999999987e-5, TOLERANCE), hand: None, hint: None },
        Row { check: corners, tag: "sketch.rs:182", port: "e579e635 sketch.rs:185",
            file: include_str!("builds-as-tag/flat-1000-by-1.1e-7-extruded.solid"),
            made: "review AQ's flat2, the control beyond the zero (1000 by 0.00000011), opened in the tag's window, Sketch 1, Extrude, Save",
            answer: Approximate(0.0011, TOLERANCE), hand: None, hint: None },
        Row { check: "neighbouring sides that retrace, before the lobe split (Outline::lobes_judged)",
            tag: "contact.rs:471 (Boundary::retraces, to the bit)", port: "e579e635 contact.rs:478 (retraces_at the zero)",
            file: include_str!("builds-as-tag/lobes-with-a-spike-5e-10-extruded.solid"),
            made: "read_as_tag's lobes (the tag's reader and writer: two lobes touching at (5, 5), a spike 5e-10 mm wide), opened in the tag's window, Sketch 1, Extrude, Save",
            answer: Approximate(500.00000005, "an outline crosses itself"), hand: None, hint: None },
        Row { check: retraces, tag: "sketch.rs:240", port: "e579e635 sketch.rs:265",
            file: include_str!("builds-as-tag/f1c-extruded-on-the-tag.solid"),
            made: "review Z6's f1c opened in the tag's window, Edit Sketch, Finish Sketch, Extrude (made and failed), Save: the tag writes the pose it solved, the three points on one vertical to the bit (N-310, M1). The other side of N-304: a feature in the document that the tag fails, failed here in the same words",
            answer: Failed("Two sides of the outline overlap."), hand: None, hint: Some(OVERLAP) },
    ]
}

#[test]
fn every_feature_the_tag_builds_from_its_own_window_builds_the_same_here() {
    let rows = table();
    assert_eq!(rows.len(), 8);
    let failures: Vec<String> = rows.iter().filter_map(|row| check(row).err().map(|e| format!("{} ({}): {e}", row.check, row.made))).collect();
    assert!(failures.is_empty(), "{} of {} rows:\n{}", failures.len(), rows.len(), failures.join("\n"));
}

fn check(row: &Row) -> Result<(), String> {
    let d = Document::from_json(row.file)?;
    if d.to_json() != row.file { return Err("not saved to the tag's own bytes".into()); }
    let extrude = d.roots().into_iter().find(|i| i.is_body()).ok_or("no body")?.id;
    let answer = tag_body::final_body(&d, extrude)
        .map(|m| (m.exact, m.volume, m.approximation_reason().map(str::to_owned)));
    let mut wrong = Vec::new();
    match (&row.answer, &answer) {
        (Failed(words), Err(said)) if said == words => {}
        (Approximate(tag, words), Ok((false, volume, Some(why)))) if why == words => {
            // The tag's volume to six places (N-280's measure).
            if (volume * 1e6).round() != (tag * 1e6).round() {
                wrong.push(format!("{volume:?} mm3, where the tag's is {tag:?} ({} {})", row.tag, row.port));
            }
            if let Some(hand) = row.hand {
                if (volume - hand).abs() > 1e-6 * hand { wrong.push(format!("{volume:?} mm3 against {hand:?} by hand")); }
            }
        }
        _ => wrong.push(format!("{answer:?}, where the tag's is {:?}", row.answer)),
    }
    let hint = d.profile_of(1).and_then(|p| p.overlap_reason());
    if hint != row.hint { wrong.push(format!("the sketch's hint {hint:?}, where the tag says {:?}", row.hint)); }
    if wrong.is_empty() { Ok(()) } else { Err(wrong.join("; ")) }
}
