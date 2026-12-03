#[path = "support/temp_place.rs"]
mod temp_place;
#[path = "support/child.rs"]
mod support;
use solid_engine::{BuildError, Engine, FacePick, Mesh, MeshEngine, PickName, Solid, SurfaceName};
use solid_model::{Axis, Document, PatternKind, Shape, ShapeKind};
use std::{fs, process::Command, sync::Arc};

fn legacy_plate() -> Document {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(
        plate,
        Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    doc.set_position(plate, [0.; 3]);
    let click = FacePick {
        point: [2., 5., 0.],
        normal: [0., 1., 0.],
    };
    let hole = doc.hole(plate, 4., None, click).unwrap();
    let face = SurfaceName {
        item: plate,
        role: "top".into(),
        curve: None,
        parents: vec![],
    };
    let mut name = PickName::new(vec![face], "the top of Box 1".into());
    name.curve_labels.push(None);
    name.set_offset([8., -3.]);
    doc.set_pick_names(hole, vec![Some(name)]);
    doc
}

struct Unavailable(&'static str);
impl Engine for Unavailable {
    fn build(&mut self, _: &Solid) -> Result<Arc<Mesh>, BuildError> {
        Err(BuildError::new(self.0))
    }
}

#[test]
fn opening_and_saving_an_offset_is_independent_of_the_engine_and_never_calls_it() {
    const TEST: &str =
        "opening_and_saving_an_offset_is_independent_of_the_engine_and_never_calls_it";
    const MODE: &str = "SOLID_TEST_LEGACY_HOLE_ENGINE";
    if let Ok(mode) = std::env::var(MODE) {
        let place = crate::temp_place::TempPlace::new("offset"); let path = place.join("offset.solid");
        let original = legacy_plate();
        let saved = original.to_json();
        fs::write(&path, &saved).unwrap();
        let (mut doc, _) = Document::open_recorded(&path).unwrap();
        assert_eq!(doc.items(), original.items());
        assert_eq!(Document::from_json(&saved).unwrap().items(), doc.items());
        assert!(!doc.is_modified() && !doc.can_undo());
        doc.save(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), saved);
        fs::remove_file(path).unwrap();
        eprintln!("finished reading and saving");
        let mut engine: Box<dyn Engine> = match mode.as_str() {
            "exact" | "mesh" => Box::new(MeshEngine::new()),
            "timeout" => Box::new(Unavailable("the exact build timed out")),
            "unavailable" => Box::new(Unavailable("the exact engine is unavailable")),
            _ => unreachable!(),
        };
        let result = engine.build(&doc.solid_of(2).unwrap());
        match mode.as_str() {
            "exact" => {
                let mesh = result.unwrap();
                assert!(mesh.exact);
                let (_, _, hit) = mesh.resolved_hole_entries().find(|r| r.0 == 2).unwrap();
                assert_eq!(hit.point, [8., 5., 3.]);
            }
            "mesh" => {
                let preview = result.unwrap();
                assert!(!preview.exact);
                // The old forced-mesh path uses the point saved beside the name.
                assert!(preview.edge_at([4., 5., 0.]).is_some());
                assert!(preview.edge_at([10., 5., 3.]).is_none());
            }
            "timeout" => assert!(result.unwrap_err().message.contains("timed out")),
            _ => assert!(result.unwrap_err().message.contains("unavailable")),
        }
        assert_eq!(doc.to_json(), saved);
        return;
    }
    for mode in ["exact", "mesh", "timeout", "unavailable"] {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .arg("--nocapture")
            .env(MODE, mode)
            .env("SOLID_ENGINE_TRACE", "1");
        if mode == "mesh" {
            child.env("SOLID_ENGINE", "mesh");
        } else {
            child.env_remove("SOLID_ENGINE");
        }
        let child = support::run_test_in_child(TEST, &mut child);
        let log = String::from_utf8_lossy(&child.stderr);
        assert!(child.status.success(), "{mode}: {log}");
        let (reading, _) = log.split_once("finished reading and saving").unwrap();
        assert!(!reading.contains("[solid-engine]"), "{mode}: {reading}");
    }
}

#[test]
fn a_pattern_resolves_the_old_seed_offset_and_a_failed_successor_leaves_it_alone() {
    let mut d = legacy_plate();
    let row = d
        .pattern(
            2,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: 12.,
                count: 2,
            },
        )
        .unwrap();
    let failed = d.shell(row, 500., None).unwrap();
    let saved = d.to_json();
    let doc = Document::from_json(&saved).unwrap();
    assert_eq!(doc.to_json(), saved);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.solid_of(row).unwrap()).unwrap();
    assert!(mesh.exact);
    // The hole rims meet the top plane at x=10 and x=22 along z=3.
    for x in [10., 22.] {
        assert!(mesh.edge_at([x, 5., 3.]).is_some(), "{x}");
    }
    let history = doc.build_history(failed, &mut engine, &|| false).unwrap();
    assert!(history.omitted.contains(&failed));
    assert_eq!(doc.to_json(), saved);
}

#[test]
fn a_missing_named_face_is_a_build_failure_and_the_file_keeps_its_offset() {
    let saved = legacy_plate()
        .to_json()
        .replace(r#""role":"top""#, r#""role":"wall""#);
    let doc = Document::from_json(&saved).unwrap();
    assert_eq!(doc.to_json(), saved);
    let err = MeshEngine::new()
        .build(&doc.solid_of(2).unwrap())
        .unwrap_err();
    assert!(err.message.contains("gone"), "{err}");
    assert!(!doc.can_undo());
}

#[test]
fn saving_an_untouched_v13_hole_preserves_even_its_original_json_spelling() {
    let place = crate::temp_place::TempPlace::new("offset-spelling"); let path = place.join("offset-spelling.solid");
    // The actual v13 Hole from the fixture is differently spaced from today's writer.
    let source = include_str!("fixtures/mirror-touch.solid")
        .replace("the top of Plate", r#"the top of Plate } ] { \"items\""#);
    let file = source.trim_end();
    let start = file.find(r#"{"id": 2, "name": "Hole 1""#).unwrap();
    let hole_bytes = &file[start..file.len() - 2];
    // Other historical fields are still discarded by the normal writer.
    let file = file.replacen(
        r#""items": "#,
        r#""pattern_previews":[{"id":2}], "it\u0065ms": "#,
        1,
    );
    fs::write(&path, file).unwrap();
    let mut doc = Document::open(&path).unwrap();
    doc.save(&path).unwrap();
    let output = fs::read_to_string(&path).unwrap();
    assert!(output.contains(hole_bytes), "{output}");
    assert!(!output.contains("pattern_previews"));
    doc.rename(2, "Blind bore");
    doc.save(&path).unwrap();
    doc.save(&path).unwrap();
    let edited = Document::open(&path).unwrap();
    assert_eq!(edited.item(2).unwrap().name, "Blind bore");
    assert!(edited.item(2).unwrap().pick_names[0]
        .as_ref()
        .unwrap()
        .offset()
        .is_some());
    fs::remove_file(path).unwrap();
}

#[test]
fn editing_an_offset_on_a_moved_and_turned_input_records_the_owner_coordinates() {
    use solid_engine::{placement_matrix, HolePlacement};
    let mut doc = legacy_plate();
    let shift = [20., 10., -12.];
    let spin = [0., 0., 90.];
    doc.set_position(1, shift);
    doc.set_rotation(1, spin);
    let stored = FacePick {
        point: [15., 12., -12.],
        normal: [-1., 0., 0.],
    };
    doc.set_hole_pick(2, stored);
    let original = doc.to_json();
    let mut doc = Document::from_json(&original).unwrap();
    let name = doc.item(2).unwrap().pick_names[0].as_ref().unwrap();
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(1).unwrap()).unwrap();
    let face =
        HolePlacement::new(&mesh, placement_matrix(shift, spin), stored, Some(name)).unwrap();
    assert!(doc.set_hole_on_face(2, 6., None, Some(&face)));
    let hole = doc.item(2).unwrap();
    let anchor = hole.pick_names[0].as_ref().unwrap().anchor().unwrap();
    let solid_model::Kind::Hole { at, .. } = hole.kind else {
        unreachable!()
    };
    for (actual, expected) in [(anchor, [8., 5., 3.]), (at.point, [15., 18., -9.])] {
        for (a, b) in actual.into_iter().zip(expected) {
            assert!(
                (a - b).abs() < 1e-8,
                "expected {expected:?}, got {actual:?}"
            );
        }
    }
    assert!(doc.undo());
    assert_eq!(doc.to_json(), original);
}
