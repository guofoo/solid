//! Replays of saved review parts. REVIEW_N_DOCUMENTS points at reviewN/work.
use solid_engine::{Mesh, MeshEngine};
use solid_model::Document;
use std::{f64::consts::PI, fs, path::PathBuf, time::Duration};

fn evaluate(file: &str) -> Result<std::sync::Arc<Mesh>, String> {
    let path = PathBuf::from(std::env::var_os("REVIEW_N_DOCUMENTS").unwrap()).join(file);
    let doc = Document::from_json(&fs::read_to_string(path).unwrap()).unwrap();
    let root = doc.roots().last().unwrap().id;
    let solid = doc.tagged_solid_of(root).unwrap();
    let limit = include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap();
    MeshEngine::new().build_within(&solid, Duration::from_secs(limit)).map_err(|e| e.message)
}

fn should_decline_inside_stock(file: &str) {
    match evaluate(file) {
        Err(reason) => assert!(reason.contains("inside"), "{file}: {reason}"),
        Ok(body) => panic!("{file}: the extra drill was accepted, volume {}", body.volume),
    }
}

#[test]
fn repeated_sketch_drill_keeps_the_height_of_its_seed() {
    should_decline_inside_stock("terrace-command.solid");
}

#[test]
fn incomplete_counterbore_seat_does_not_cut_the_edge() {
    let body = evaluate("seat-command.solid").unwrap();
    let desired = 18000. - 2. * PI * (2.25 * 6. + (16. - 2.25) * 2.);
    assert!((body.volume - desired).abs() < 0.001, "wanted {desired}, got {}", body.volume);
}

#[test]
fn near_coincident_bore_cannot_increase_reported_volume() {
    let (r, d, h): (f64, f64, f64) = (50., 0.00001, 1000.);
    let added_area = 2. * r * r * (d / (2. * r)).asin() + d * (r*r - d*d/4.).sqrt();
    let desired = 90000000. - (PI*r*r + added_area)*h;
    let shown = evaluate("tolerance-commands-50.solid").unwrap().shown_volume(0.).shown();
    assert!((shown - desired).abs() <= 0.1, "wanted {desired}, window-scale numeral {shown}");
}

#[test]
fn a_lateral_translation_does_not_change_which_flat_face_is_higher() {
    should_decline_inside_stock("placed-step-199000-0.0002.solid");
    should_decline_inside_stock("placed-step-201000-0.0002.solid");
}

