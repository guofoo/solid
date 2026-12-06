//! Patterned cuts build exact, in the display worker as after reopening (N-081). The counts
//! are the process's, so the counting cases run one by one in a single test.
use solid_engine::{exact_cost, DisplayWorker, Engine, Job, MeshEngine};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Plane3, Shape, ShapeKind};
use std::time::Duration;

const LAST: Duration = Duration::from_secs(120);
const GATE_WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn document(name: &str) -> Document {
    let text = match name {
        "knob2" => include_str!("fixtures/knob2.solid"),
        "cover-6x4" => include_str!("fixtures/cover-6x4.solid"),
        "cover-v1" => include_str!("fixtures/cover-v1.solid"),
        _ => unreachable!(),
    };
    Document::from_json(text).unwrap()
}

/// The knob with `count` flutes round its head.
fn knob(count: u32) -> Document {
    let text = include_str!("fixtures/knob2.solid");
    assert!(text.contains("\"count\": 12"));
    Document::from_json(&text.replace("\"count\": 12", &format!("\"count\": {count}"))).unwrap()
}

fn root(doc: &Document) -> ItemId {
    let roots = doc.roots();
    assert_eq!(roots.len(), 1);
    roots[0].id
}

fn near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!((actual - expected).abs() <= tolerance, "{what}: {actual} vs {expected} within {tolerance}");
}

/// The display worker's final answer for the part's one body, as the window gets it.
fn displayed(doc: &Document) -> std::sync::Arc<solid_engine::Mesh> {
    let (wake, woken) = std::sync::mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    let id = root(doc);
    worker.submit(Job { revision: 1, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
    loop {
        woken.recv_timeout(GATE_WAIT).expect("waiting for the display worker's final answer");
        while let Some((built, final_answer)) = worker.poll() {
            if final_answer {
                return built.bodies.into_iter().next().unwrap().1.unwrap();
            }
        }
    }
}

fn the_knob_and_the_vented_cover_end_exact_in_the_display_worker() {
    for (name, volume) in [("knob2", 22036.2655), ("cover-6x4", 90936.6812)] {
        let mesh = displayed(&document(name));
        assert!(mesh.exact, "{name}: {:?}", mesh.approximation_reason());
        near(mesh.volume, volume, 1e-3, name);
    }
}

#[test]
fn mirrored_seats_on_the_rounded_cover_keep_their_whole_rims() {
    let mesh = displayed(&document("cover-v1"));
    assert!(mesh.exact);
    near(mesh.volume, 50774.977578, 0.0005, "cover-v1");
}

fn add_box(doc: &mut Document, size: [f64; 3], position: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    doc.set_position(id, position);
    id
}

fn add_cylinder(doc: &mut Document, radius: f64, height: f64, position: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Cylinder);
    doc.set_shape(id, Shape::Cylinder { radius, height });
    doc.set_position(id, position);
    id
}

#[test]
fn patterns_of_cuts_and_bosses_and_their_neighbours_are_exact_and_count_their_work() {
    the_knob_and_the_vented_cover_end_exact_in_the_display_worker();
    let mut cases: Vec<(String, Document, Option<f64>)> = Vec::new();
    for count in [12, 16, 24] {
        cases.push((format!("{count} flutes round the filleted knob"), knob(count), (count == 12).then_some(22036.2655)));
    }
    // Eight bosses 6 dia x 5 round a plate, and a row of four slots cut and mirrored.
    let mut d = Document::new();
    let plate = add_box(&mut d, [80., 6., 80.], [0.; 3]);
    let boss = add_cylinder(&mut d, 3., 5., [25., 5.5, 0.]);
    let joined = d.combine(CombineMode::Union, &[plate, boss]).unwrap();
    d.pattern(joined, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 8 }).unwrap();
    // A pattern of the boss as a feature, not of the whole part.
    let json = d.to_json();
    let source = format!("\"pattern\": {{\"source\": {joined},");
    assert!(json.contains(&source), "{json}");
    let d = Document::from_json(&json.replace(&source, &format!("{source} \"whole_body\": false,"))).unwrap();
    let bosses = 80. * 6. * 80. + 8. * std::f64::consts::PI * 9. * 5.;
    cases.push(("a pattern of eight bosses".into(), d, Some(bosses)));
    let mut d = Document::new();
    let plate = add_box(&mut d, [100., 8., 60.], [0.; 3]);
    let slot = add_box(&mut d, [4., 20., 12.], [-30., 0., 15.]);
    let cut = d.combine(CombineMode::Cut, &[plate, slot]).unwrap();
    let row = d.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 4 }).unwrap();
    d.mirror_with_mode(row, Plane3::Xy, 0., true, false).unwrap();
    cases.push(("a mirror of a patterned cut".into(), d, Some(100. * 8. * 60. - 8. * 4. * 8. * 12.)));
    for (what, doc, volume) in cases {
        let solid = doc.tagged_solid_of(root(&doc)).unwrap();
        let (mesh, cost) = exact_cost(|| MeshEngine::new().build_within(&solid, LAST));
        let mesh = mesh.unwrap_or_else(|e| panic!("{what}: {}", e.message));
        eprintln!("{what}: exact={} volume={:.4} cpu_ms={:.0} booleans={} integrals={} faces={}",
            mesh.exact, mesh.volume, cost.cpu.as_secs_f64() * 1e3, cost.booleans, cost.volume_integrals, cost.faces_integrated);
        assert!(mesh.exact, "{what}: {:?}", mesh.approximation_reason());
        if let Some(volume) = volume { near(mesh.volume, volume, 1e-6 * volume, &what); }
        // The triangle engine agrees to within its facets, where it can build the part alone
        // (the knob's sketches on its faces need the exact body).
        if let Ok(preview) = MeshEngine::mesh_only().build(&doc.solid_of(root(&doc)).unwrap()) {
            near(mesh.volume, preview.volume, 0.01 * preview.volume, &what);
        }
        // One check per copy on a piece of its own, not one per copy on the whole part: the
        // copies' checks integrate whole bodies a few times, not once per copy.
        assert!(cost.volume_integrals <= 200, "{what}: {} volume integrals", cost.volume_integrals);
    }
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
            match engine.build_within(&solid, Duration::from_secs(600)) {
                Ok(mesh) => eprintln!("==== {name} / {}: exact={} volume={:.4}", item.name, mesh.exact, mesh.volume),
                Err(e) => eprintln!("==== {name} / {}: failed {}", item.name, e.message),
            }
        }
    }
}
