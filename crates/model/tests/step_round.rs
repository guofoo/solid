//! The README's reader exported the tour's Plate to STEP and opened it again: the window had
//! read 71563.183 mm3 and the STEP 71563.157. This is that part (the tour's file as it was
//! saved, `step_round/tour.solid`, kept out of the table of volumes): its exact body, the body
//! the STEP writer measures, the body read back and that body built again all give one number
//! to the digits the window writes, and the area likewise.
use solid_engine::{import_step, rounded_within, Engine, MeshEngine, Solid, StepFile};
use solid_model::Document;

#[test]
fn an_exact_part_exported_and_read_back_has_the_same_volume_and_area_to_the_digits_shown() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/step_round/tour.solid");
    let doc = Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut compared = 0;
    for root in doc.roots().into_iter().filter(|r| r.is_body()) {
        let solid = doc.tagged_solid_of(root.id).unwrap();
        let shown = MeshEngine::new().build(&solid).unwrap();
        assert!(shown.exact, "{}", root.name);
        let mut file = StepFile::default();
        let (written, _) = file.add(&root.name, &solid, root.position, root.rotation).unwrap();
        let text = String::from_utf8(file.finish().unwrap()).unwrap();
        let back = import_step(&text).unwrap();
        let [(_, body)] = &back.bodies[..] else { panic!("{}: {} bodies read back", root.name, back.bodies.len()) };
        let again = MeshEngine::new().build(&Solid::Imported(body.clone())).unwrap();
        assert!(again.exact, "{}", root.name);
        let volume = |v: f64| rounded_within(v, shown.volume_error().unwrap());
        let area = |a: f64| rounded_within(a, shown.area_error().unwrap());
        let window = (volume(shown.volume), area(shown.area));
        for (what, v, a) in [("written", written, shown.area), ("read back", body.volume(), body.area()), ("built again", again.volume, again.area)] {
            // Rounded to the step the window writes (0.001 mm3 here), the numbers agree.
            assert!((volume(v) - window.0).abs() < 1e-3 / 2., "{} {what}: {v} mm3 against {} in the window", root.name, shown.volume);
            assert!((area(a) - window.1).abs() < 1e-3 / 2., "{} {what}: {a} mm2 against {} in the window", root.name, shown.area);
        }
        compared += 1;
    }
    assert_eq!(compared, 2);
}
