//! smalls2 B (the thirteenth by-hand session, finding 6): a fillet picked on the link's near
//! straight edge runs on round the tangent loop. Where the face too narrow for it is beside an
//! edge it reached by running on, its failure does not say "this edge"; where the narrow face
//! is beside the picked edge, it does. The link is the session's own part.
use solid_engine::{DisplayWorker, Job, Mesh};
use solid_model::{Document, Kind};
use std::{sync::{Arc, mpsc}, time::{Duration, Instant}};

const LINK: &str = include_str!("../../../docs/notes/2026-12-11/by-hand-13-parts/s7-fillet.solid.unchecked");
const WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const FILLET: u64 = 8;
const MIRROR: u64 = 7;
/// The near straight edge (picked by the session) and the far one, beside the 5 mm face.
const NEAR: [f64; 3] = [35., 10., 0.];
const FAR: [f64; 3] = [35., 10., -24.];

fn build(doc: &Document, id: u64) -> Result<Arc<Mesh>, String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
    let deadline = Instant::now() + WAIT;
    loop {
        while let Some((mut built, last)) = worker.poll() {
            if last && built.revision == 1 { return built.bodies.pop().unwrap().1.map_err(|e| e.message); }
        }
        if let Some(error) = worker.take_failure() { panic!("building row {id}: {error}"); }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("waiting for the final body of row {id}"));
    }
}

/// The session's Fillet 1 taken out and a fillet of this radius made on Mirror 1 at the point.
fn fillet(radius: f64, at: [f64; 3]) -> (Document, u64) {
    let mut doc = Document::from_json(LINK).unwrap();
    assert!(matches!(doc.item(FILLET).unwrap().kind, Kind::Fillet { .. }));
    doc.delete_unasked(&[FILLET], &Default::default()).unwrap();
    let id = doc.fillet(MIRROR, radius, vec![at]).unwrap();
    (doc, id)
}

fn built(radius: f64, at: [f64; 3]) -> Result<Arc<Mesh>, String> {
    let (doc, id) = fillet(radius, at);
    build(&doc, id)
}

#[test]
fn a_fillet_that_runs_on_does_not_say_this_edge_of_an_edge_it_was_not_picked_on() {
    // r4 builds: the session's hand figure.
    let round = built(4., NEAR).unwrap();
    assert!((round.volume - 19598.262).abs() < 0.001, "{}", round.volume);
    let mut wrong = Vec::new();
    for radius in [5.5, 11.] {
        let said = built(radius, NEAR).unwrap_err();
        if said.contains("this edge") || !said.contains("5 mm wide beside an edge this fillet runs on to from the edge picked") {
            wrong.push(format!("r{radius} on the near edge: {said}"));
        }
        // Picked on the far edge itself, the narrow face is beside the picked edge.
        let said = built(radius, FAR).unwrap_err();
        if !said.contains("5 mm wide beside this edge") { wrong.push(format!("r{radius} on the far edge: {said}")); }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
