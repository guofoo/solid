//! The fifth by-hand session's finding N7 (N-088): the knob's Revolve 1 read 38288.16 mm3 where
//! the designer's figure was 38,288.271. Three checks of the body, independent of the display:
//! Pappus from the saved sketch, the same integral at 1e-11, and the STEP file read back by the
//! independent reader. All give pi x 12187.5 = 38,288.160: the body and the window are right.
//! And on the designer's parts the window's bound on an exact volume holds with ten times to spare.
#[path = "support/temp_place.rs"]
mod temp_place;
use solid_engine::*;
use solid_model::Document;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The volume of `points` (a closed polygon in the sketch's x, y) revolved about the y axis.
fn pappus(points: &[[f64; 2]]) -> f64 {
    let mut moment = 0.;
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let cross = a[0] * b[1] - b[0] * a[1];
        moment += (a[0] + b[0]) * cross / 6.;
    }
    (2. * PI * moment).abs()
}

/// The points of the file's first sketch, in the order saved. In the knob's Sketch 1, points 1
/// to 6 are the outline's corners in order (Line n runs from point n to point n + 1).
fn first_sketch_points(file: &Path) -> Vec<[f64; 2]> {
    let text = std::fs::read_to_string(file).unwrap();
    let start = text.find("\"points\"").unwrap();
    let end = start + text[start..].find("\"curves\"").unwrap();
    text[start..end]
        .split("\"at\":")
        .skip(1)
        .map(|chunk| {
            let inner = &chunk[chunk.find('[').unwrap() + 1..chunk.find(']').unwrap()];
            let xy: Vec<f64> = inner.split(',').map(|v| v.trim().parse().unwrap()).collect();
            [xy[0], xy[1]]
        })
        .collect()
}

#[test]
fn the_knobs_revolve_is_the_formulas_by_three_checks_and_the_window_is_right() {
    let dir = crate::temp_place::TempPlace::new("digits");
    std::fs::create_dir_all(&dir).unwrap();
    for (file, formula) in [("knob.solid", PI * 12187.5), ("knob-v1.solid", PI * 8137.5)] {
        let path = root().join("crates/model/tests/digits").join(file);
        // Pappus, from the points the file saved (points 1 to 6 are the outline's corners).
        let outline = first_sketch_points(&path)[..6].to_vec();
        let by_pappus = pappus(&outline);
        // The window's number, and the STEP file of the same body.
        let doc = Document::open(&path).unwrap();
        let solid = doc.tagged_solid_of(2).unwrap();
        let mut step = StepFile::default();
        let (shown, _) = step.add("knob", &solid, [0.; 3], [0.; 3]).unwrap();
        let text = String::from_utf8(step.finish().unwrap()).unwrap();
        let written = dir.join(format!("{file}.step"));
        std::fs::write(&written, &text).unwrap();
        let out = std::process::Command::new("python3")
            .args(["-B", concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/tests/step_readback/check.py")])
            .arg(&written)
            .output()
            .unwrap();
        assert!(out.status.success(), "{file}: {}", String::from_utf8_lossy(&out.stderr));
        let out = String::from_utf8_lossy(&out.stdout);
        let read: f64 = out[out.find("\"volume\": ").unwrap() + 10..].split([',', '}']).next().unwrap().trim().parse().unwrap();
        // The same integral, a hundred times finer.
        let fine = integrate_exact(&solid, vec![1e-11]).unwrap()[0].0;
        eprintln!("{file}: shown {shown:.6}, Pappus {by_pappus:.6}, reader {read:.6}, at 1e-11 {fine:.6}, formula {formula:.6}");
        for (what, v) in [("Pappus", by_pappus), ("the STEP reader", read), ("the integral at 1e-11", fine), ("the window", shown)] {
            assert!((v - formula).abs() < 1e-6, "{file}: {what} gives {v}, the formula {formula}");
        }
    }
    // The designer's figure for the edited knob was not pi x 12187.5.
    assert!((PI * 12187.5 - 38_288.271).abs() > 0.1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn on_the_designers_parts_an_exact_volumes_bound_holds_ten_times_over() {
    for (file, id) in [
        ("crates/model/tests/digits/knob.solid", Some(2)),
        ("tools/gate/parts/cover-v1.solid", None),
        ("tools/gate/parts/enclosure.solid", None),
        ("crates/model/tests/fixtures/recheck-border.solid", None::<u64>),
    ] {
        let doc = Document::open(&root().join(file)).unwrap();
        let item = id.map_or_else(|| doc.roots().into_iter().find(|i| i.is_body()).unwrap().id, |id| id);
        let solid = doc.tagged_solid_of(item).unwrap();
        let mesh = MeshEngine::new().build_within(&solid, std::time::Duration::from_secs(120)).unwrap();
        assert!(mesh.exact, "{file}: {:?}", mesh.approximation_reason());
        let fine = integrate_exact(&solid, vec![1e-11]).unwrap()[0];
        let (error, area_error) = (mesh.volume_error().unwrap(), mesh.area_error().unwrap());
        eprintln!("{file}: {:.6} vs {:.6} at 1e-11, off {:.1e} of a bound {error:.1e}; shown {}; area off {:.1e} of {area_error:.1e}",
            mesh.volume, fine.0, mesh.volume - fine.0, rounded_within(mesh.volume, error), mesh.area - fine.1);
        assert!((mesh.volume - fine.0).abs() * 10. <= error, "{file}");
        assert!((mesh.area - fine.1).abs() * 10. <= area_error, "{file}");
        // A part of this size keeps three decimals.
        assert_eq!(shown_step(error), 1e-3, "{file}");
    }
}
