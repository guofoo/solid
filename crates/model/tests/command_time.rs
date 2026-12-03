//! What a new feature costs in CPU, on the designer's parts of the fifth by-hand session
//! (N-088): the command's build against the display worker's. Counts and CPU, never a clock.
use solid_engine::{exact_cost, Engine, FacePick, MeshEngine, Solid};
use solid_model::Document;
use std::time::Duration;

const LAST: Duration = Duration::from_secs(120);

fn document(name: &str) -> Document {
    let text = match name {
        "cover-mirror" => include_str!("fixtures/by-hand-5/cover-mirror-timeout.solid"),
        "cap" => include_str!("fixtures/by-hand-5/cap.solid"),
        _ => unreachable!(),
    };
    Document::from_json(text).unwrap()
}

fn hole_job(doc: &Document, root: u64, stock: &solid_engine::Mesh, at: FacePick) -> Solid {
    let source = doc.tagged_solid_of(root).unwrap();
    let face = stock.face_at(at.point, at.normal).unwrap() as usize;
    let feature = Solid::Hole {
        shape: Default::default(),
        solid: Box::new(Solid::Placed { solid: Box::new(source), position: [0.; 3], rotation: [0.; 3] }),
        diameter: 5., depth: None, at,
    };
    let mut tag = doc.new_feature_tag("Hole");
    tag.set_display_up([0., 1., 0.]);
    tag.capture = true;
    tag.set_face_hit(Some(at.point));
    tag.picks = vec![stock.face_name(face).cloned()];
    feature.tagged(tag)
}

#[test]
#[ignore = "a measurement: run alone with --ignored --nocapture"]
fn measure_the_designers_new_features() {
    for name in ["cover-mirror", "cap"] {
        let doc = document(name);
        let root = doc.roots().iter().find(|i| i.is_body()).unwrap().id;
        let mut display = MeshEngine::new();
        let (stock, cost) = exact_cost(|| display.build_within(&doc.tagged_solid_of(root).unwrap(), LAST));
        let stock = stock.unwrap();
        eprintln!("{name}: stock exact={} volume={:.3} cost={cost:?}", stock.exact, stock.volume);
        let top = stock.face_info.iter().enumerate()
            .filter(|(_, f)| f.normal.is_some_and(|n| n[1] > 0.999))
            .map(|(i, f)| (i, f.middle)).collect::<Vec<_>>();
        eprintln!("{name}: up faces {top:?}");
        let low = top.iter().min_by(|a, b| a.1[1].total_cmp(&b.1[1])).unwrap().1;
        let at = FacePick { point: low, normal: [0., 1., 0.] };
        let job = hole_job(&doc, root, &stock, at);
        let (command, cost) = exact_cost(|| MeshEngine::for_command().build(&job));
        eprintln!("{name}: command hole (cold) ok={} exact={:?} cost={cost:?} {:?}", command.is_ok(),
            command.as_ref().map(|m| m.exact).ok(), command.as_ref().err().map(|e| e.message.clone()));
        let (warm, cost) = exact_cost(|| display.build_within(&job, LAST));
        eprintln!("{name}: display hole (warm) exact={:?} volume={:?} cost={cost:?}",
            warm.as_ref().map(|m| m.exact).ok(), warm.as_ref().map(|m| m.volume).ok());
    }
}

#[test]
#[ignore = "a measurement: run alone with --ignored --nocapture"]
fn measure_the_knobs_reversed_hole_to_next() {
    let text = include_str!("fixtures/by-hand-5/knob-hole-timeout.solid");
    for reversed in [false, true] {
        let doc = Document::from_json(&text.replace("\"reversed\": true", &format!("\"reversed\": {reversed}"))).unwrap();
        let root = doc.roots().iter().find(|i| i.is_body()).unwrap().id;
        let (mesh, cost) = exact_cost(|| MeshEngine::new().build_within(&doc.tagged_solid_of(root).unwrap(), LAST));
        eprintln!("knob reversed={reversed}: {:?} cost={cost:?}", mesh.map(|m| (m.exact, m.volume, m.approximation_reason().map(str::to_owned))));
    }
}
