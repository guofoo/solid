//! A radial Hole Up to Next through the wall of a revolved hub, from every side (N-090,
//! finding 3 of the sixth by-hand session).
//!
//! The cause of the false refusal: the keyway opens the revolved bore, which the kernel then
//! leaves as two faces that meet along a straight line at the revolve's seam (+X, in the
//! sketch's plane), and a drill from Right +30 runs exactly along that line. Because the bore's
//! other trims include one against a face that is not flat (the chamfer's cone), the trim-edge
//! test took every unpaired chord of the bore as possibly bowed, that straight line too; its
//! chord band made the near side of the bore an uncertain exit, so the far outside of the hub
//! counted as where the drill clears its wall, and the far side of the bore as a wall met
//! again before it.
use solid_engine::{MeshEngine, Outline};
use solid_model::{CombineMode, Document, ExtrusionEnd};
use std::f64::consts::PI;

// The same exact CPU allowance as the display worker.
const CPU: std::time::Duration = std::time::Duration::from_secs(120);
// The designer's file as kept with the session's notes (as `up_to_next_drills.rs` keeps the pillow), so
// the table of volumes, which reads every `tests/fixtures` part, is not changed by it.
const HUB: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub-tapped-utn-fail.solid");
const CHAMFERS: u64 = 9;
const PLANE: u64 = 10;
const HOLE: u64 = 12;
const DRILL: f64 = 2.1;
const OUTSIDE: f64 = 22.5;
const BORE: f64 = 10.;
const KEYWAY_FLOOR: f64 = 12.8;

/// The four sides: Right +30, Right -30, Front +30, Front -30. The keyway is towards -Z.
const SIDES: [(&str, f64); 4] = [("yz", 30.), ("yz", -30.), ("xy", 30.), ("xy", -30.)];

fn with_plane(text: &str, base: &str, offset: f64) -> Document {
    let from = r#""plane": {"offset": 30.0, "base": "yz"}"#;
    assert!(text.contains(from));
    let text = text.replace(from, &format!(r#""plane": {{"offset": {offset:?}, "base": "{base}"}}"#));
    Document::from_json(&text).unwrap()
}

fn replaced(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

/// The hub with a second keyway opposite the first, in the same sketch.
fn two_keyways() -> String {
    let text = replaced(
        HUB,
        r#"{"id": 7, "at": [0.0, 0.0]}]"#,
        r#"{"id": 7, "at": [0.0, 0.0]}, {"id": 8, "at": [-3.0, -5.0]}, {"id": 9, "at": [3.0, -5.0]}, {"id": 10, "at": [3.0, -12.8]}, {"id": 11, "at": [-3.0, -12.8]}]"#,
    );
    let text = replaced(
        &text,
        r#""construction": true, "guide": true}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}, {"id": 5, "number": 1, "type": "length", "curve": 1, "value": 6.0}"#,
        r#""construction": true, "guide": true}, {"id": 6, "number": 6, "type": "line", "a": 8, "b": 9}, {"id": 7, "number": 7, "type": "line", "a": 9, "b": 10}, {"id": 8, "number": 8, "type": "line", "a": 10, "b": 11}, {"id": 9, "number": 9, "type": "line", "a": 11, "b": 8}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}, {"id": 5, "number": 1, "type": "length", "curve": 1, "value": 6.0}"#,
    );
    let text = replaced(
        &text,
        r#"[{"id": 2, "curves": [1, 2, 3, 4], "rectangle": true}]"#,
        r#"[{"id": 2, "curves": [1, 2, 3, 4], "rectangle": true}, {"id": 3, "curves": [6, 7, 8, 9], "rectangle": true}]"#,
    );
    let text = replaced(&text, r#""next_ids": [8, 6, 13]"#, r#""next_ids": [12, 10, 13]"#);
    // The chamfered piece of the bore's rim ended at the one keyway's side; it is found
    // again by its point among the pieces the second keyway leaves.
    replaced(&text, r#","ends":[[],[{"item":6,"role":"side","curve":4}]]"#, r#","ends":[[{"item":6,"role":"side","curve":4}],[{"item":6,"role":"side","curve":9}]]"#)
}

fn build(doc: &Document, id: u64) -> Result<std::sync::Arc<solid_engine::Mesh>, String> {
    MeshEngine::new().build_within(&doc.tagged_solid_of(id).unwrap(), CPU).map_err(|e| e.message)
}

fn exact_volume(doc: &Document, id: u64, case: &str) -> f64 {
    let body = build(doc, id).unwrap_or_else(|e| panic!("{case}: {e}"));
    assert!(body.exact, "{case}: {:?}", body.approximation_reason());
    body.volume
}

fn near(measured: f64, expected: f64, case: &str) {
    assert!((measured - expected).abs() < 0.0005, "{case}: {measured:.9} versus {expected:.9}");
}

fn chord(radius: f64, z: f64) -> f64 {
    (radius * radius - z * z).sqrt()
}

// Integrate the axial material length over the drill's disk, as `up_to_next_drills.rs` does.
fn removed(a: f64, offset: f64, length: impl Fn(f64) -> f64) -> f64 {
    let n = 16384;
    let step = PI / n as f64;
    (0..=n)
        .map(|i| {
            let t = i as f64 * step - PI / 2.;
            let weight = if i == 0 || i == n { 1. } else if i % 2 == 0 { 2. } else { 4. };
            weight * 2. * (a * t.cos()).powi(2) * length(offset + a * t.sin()) * step / 3.
        })
        .sum()
}

/// Through the hub's wall into the round bore.
fn into_the_bore() -> f64 {
    removed(DRILL, 0., |z| chord(OUTSIDE, z) - chord(BORE, z))
}

/// Through the hub's wall into the keyway's slot, whose floor is flat.
fn into_the_keyway() -> f64 {
    removed(DRILL, 0., |x| chord(OUTSIDE, x) - KEYWAY_FLOOR)
}

#[test]
fn the_tapped_hole_up_to_next_builds_from_every_side_of_the_hub() {
    let stock = exact_volume(&Document::from_json(HUB).unwrap(), CHAMFERS, "the chamfers");
    // The designer's Blind 15 from Right +30, which is the same drill.
    near(stock - into_the_bore(), 93_529.607, "the hand figure");
    for (base, offset) in SIDES {
        let case = format!("{base} {offset}");
        let volume = exact_volume(&with_plane(HUB, base, offset), HOLE, &case);
        // From Front -30 the drill is over the keyway and leaves the wall into its slot.
        let expected = stock - if (base, offset) == ("xy", -30.) { into_the_keyway() } else { into_the_bore() };
        near(volume, expected, &case);
    }
}

#[test]
fn an_extrude_cut_up_to_next_in_place_of_the_hole_cuts_the_same_from_every_side() {
    let stock = exact_volume(&Document::from_json(HUB).unwrap(), CHAMFERS, "the chamfers");
    for (base, offset) in SIDES {
        let case = format!("cut {base} {offset}");
        let mut doc = with_plane(HUB, base, offset);
        doc.delete_features(&[HOLE]).unwrap();
        let sketch = doc.add_sketch_on_plane(PLANE).unwrap();
        doc.try_sketch_add(sketch, Outline::Circle { center: [0., 25.], radius: DRILL }).unwrap();
        // Towards the hub's axis, from the plane's side.
        let (cut, _) = doc.extrude_on_body(CombineMode::Cut, CHAMFERS, sketch, -offset.signum() * 10.).unwrap();
        doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None).unwrap();
        let volume = exact_volume(&doc, cut, &case);
        let expected = stock - if (base, offset) == ("xy", -30.) { into_the_keyway() } else { into_the_bore() };
        near(volume, expected, &case);
    }
}

#[test]
fn a_bore_with_two_keyways_takes_the_hole_from_every_side() {
    let text = two_keyways();
    let stock = exact_volume(&Document::from_json(&text).unwrap(), CHAMFERS, "two keyways");
    for (base, offset) in SIDES {
        let case = format!("two keyways {base} {offset}");
        let volume = exact_volume(&with_plane(&text, base, offset), HOLE, &case);
        let expected = stock - if base == "xy" { into_the_keyway() } else { into_the_bore() };
        near(volume, expected, &case);
    }
}

#[test]
fn the_same_hub_revolved_half_way_takes_the_hole_from_every_side_it_has() {
    let text = replaced(HUB, r#""revolve": {"sketch": 1, "angle": 360.0}"#, r#""revolve": {"sketch": 1, "angle": 180.0}"#);
    // Hole 1's ring of counterbores puts two on the half's cut faces: suppressed.
    let text = text.replacen(r#""suppressed": false"#, r#""suppressed": true"#, 1);
    // The chamfer's piece of the bore's rim is not on the half: it chamfers the outside only.
    let text = replaced(
        &text,
        r#",{"faces":[{"item":2,"role":"side","curve":5},{"item":2,"role":"side","curve":6}],"description":"Revolve 1 edge (Line 5 / Line 6)","curve_labels":["Line 5","Line 6"],"ends":[[],[{"item":6,"role":"side","curve":4}]]}"#,
        "",
    );
    let text = replaced(&text, ", [-5.783271194228752, 39.99999999999999, 8.158049662388919]]", "]");
    let text = replaced(&text, r#", {"id": 5, "type": "vertical_points", "a": 1, "b": 4}]"#, "]");
    let stock = exact_volume(&with_plane(&text, "yz", 30.), CHAMFERS, "the half");
    for (base, offset) in SIDES {
        for u in [-5., 5.] {
            let case = format!("half {base} {offset} at {u}");
            let moved = replaced(&text, r#"{"id": 1, "at": [-0.0, 25.0]}"#, &format!(r#"{{"id": 1, "at": [{u:?}, 25.0]}}"#));
            let doc = with_plane(&moved, base, offset);
            match (base, u > 0.) {
                // From Right, 5 mm into the half: through its wall into the bore.
                ("yz", true) => near(
                    exact_volume(&doc, HOLE, &case),
                    stock - removed(DRILL, 5., |z| chord(OUTSIDE, z) - chord(BORE, z)),
                    &case,
                ),
                ("yz", false) => {
                    let reason = build(&doc, HOLE).unwrap_err();
                    assert!(reason.contains("its axis misses it"), "{case}: {reason}");
                }
                // From Front, the drill leaves the half through its cut face: no void.
                _ => {
                    let reason = build(&doc, HOLE).unwrap_err();
                    assert!(reason.contains("finds no void"), "{case}: {reason}");
                }
            }
        }
    }
}
