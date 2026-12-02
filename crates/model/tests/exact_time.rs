//! Exact builds of patterned cuts finish inside the display worker's first allowance (N-081).
use solid_engine::MeshEngine;
use solid_model::Document;
use std::time::Duration;

fn document(name: &str) -> Document {
    let text = match name {
        "knob2" => include_str!("fixtures/knob2.solid"),
        "cover-6x4" => include_str!("fixtures/cover-6x4.solid"),
        "cover-v1" => include_str!("fixtures/cover-v1.solid"),
        _ => unreachable!(),
    };
    Document::from_json(text).unwrap()
}

/// Run with `SOLID_ENGINE_TRACE=1 cargo test --release --offline -p solid-model --test
/// exact_time -- --ignored --nocapture --test-threads=1`: each feature row of the two parts
/// is built exact in a fresh engine, with its CPU time and its kernel stages.
#[test]
#[ignore]
fn where_the_time_goes() {
    for name in ["knob2", "cover-6x4"] {
        let doc = document(name);
        for item in doc.items() {
            if item.name.starts_with("Sketch") { continue; }
            let Some(solid) = doc.tagged_solid_of(item.id) else { continue };
            eprintln!("==== {name} / {} (fresh engine)", item.name);
            let mut engine = MeshEngine::new();
            let result = engine.build_within(&solid, Duration::from_secs(600));
            match result {
                Ok(mesh) => eprintln!("==== {name} / {}: exact={} volume={:.4}", item.name, mesh.exact, mesh.volume),
                Err(e) => eprintln!("==== {name} / {}: failed {}", item.name, e.message),
            }
        }
    }
}
