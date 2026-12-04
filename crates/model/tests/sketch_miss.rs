//! Review J, finding 4 (N-088, N-094): a stored sketch within 0.000001 mm of its dimensions is
//! kept as stored, and the body's numbers are then written only to the digits that its
//! dimensions bear out. A block drawn 400 x 200, extruded 100, with one corner 0.00000099 mm off
//! in the file read 8,000,000.010 mm3 beside labels that say 400 x 200 x 100; a block solved by
//! this app keeps its three decimals.
use solid_engine::{rounded_within, shown_step, Constraint, MeshEngine, Outline, Plane};
use solid_model::Document;
use std::time::Duration;

/// A build waits for its answer up to the gate's hang seconds (decision N-078), never a
/// deadline of its own.
fn hang() -> Duration {
    Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap())
}


fn block() -> (Document, u64, u64) {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Rect { center: [200., 100.], size: [400., 200.] }).unwrap();
    doc.sketch_constrain(s, Constraint::Fix(1)).unwrap();
    doc.sketch_constrain(s, Constraint::Length(1, 400.)).unwrap();
    doc.sketch_constrain(s, Constraint::Length(2, 200.)).unwrap();
    let ex = doc.extrude(s, 100.).unwrap();
    (doc, s, ex)
}

#[test]
fn a_stored_sketch_off_its_dimensions_writes_no_digit_they_contradict_and_a_solved_one_keeps_its_digits() {
    let mut engine = MeshEngine::new();
    // Solved by this app: its miss is rounding, and the volume keeps three decimals.
    let (doc, s, ex) = block();
    let solved_miss = doc.sketch_miss(ex);
    let mesh = engine.build_within(&doc.tagged_solid_of(ex).unwrap(), hang()).unwrap();
    assert!(mesh.exact);
    let volume = mesh.shown_volume(solved_miss);
    eprintln!("solved: miss {solved_miss:.1e} mm, {:.6} +- {:.1e}, written {}", volume.value, volume.error, rounded_within(volume.value, volume.error));
    assert!(solved_miss < 1e-9, "{solved_miss}");
    assert_eq!(shown_step(volume.error), 1e-3);
    assert_eq!(volume.shown(), volume.value);

    // The same file with corner 3 moved 0.00000099 mm: kept as stored, not marked changed.
    let text = doc.to_json();
    let at = text.find("[400.0, 200.0]").expect("corner 3 in the text");
    let edited = format!("{}[400.00000099, 200.0]{}", &text[..at], &text[at + "[400.0, 200.0]".len()..]);
    let stored = Document::from_json(&edited).unwrap();
    assert!(!stored.is_modified());
    assert_eq!(stored.to_json(), edited, "a file is not changed by being opened");
    let miss = stored.sketch_miss(ex);
    assert!((miss - 9.9e-7).abs() < 1e-9, "the sketch misses Length 1 = 400 by {miss}");
    assert_eq!(stored.sketch_miss(s), miss, "the sketch itself");
    let mesh = engine.build_within(&stored.tagged_solid_of(ex).unwrap(), hang()).unwrap();
    assert!(mesh.exact);
    let volume = mesh.shown_volume(miss);
    let written = volume.shown();
    eprintln!("stored: miss {miss:.2e} mm, {:.6} +- {:.2e}, written {written}", volume.value, volume.error);
    // The body holds what the file holds: 8,000,000.0099 (a corner 0.99e-6 out on a side of 200).
    assert!((mesh.volume - 8_000_000.0099).abs() < 1e-6, "{}", mesh.volume);
    // The dimensions say 8,000,000: the digits written agree with them to the step written.
    assert!((written - 8_000_000.).abs() <= shown_step(volume.error) / 2., "written {written}");
    assert!(shown_step(volume.error) > 1e-3, "8,000,000.010 is not written");
    // Area and centre carry the same miss.
    let area = mesh.shown_area(miss);
    assert!((area.shown() - 2. * (400. * 200. + 400. * 100. + 200. * 100.)).abs() <= shown_step(area.error) / 2., "{area:?}");
    let (centre, error) = mesh.shown_centre(miss);
    for (got, want) in centre.iter().zip([200., 100., 50.]) {
        assert!((rounded_within(*got, error) - want).abs() <= shown_step(error) / 2. + 1e-9, "{centre:?} +- {error}");
    }
}
