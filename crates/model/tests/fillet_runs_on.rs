//! smalls2 B (the thirteenth by-hand session, finding 6): a fillet picked on the link's near
//! straight edge runs on round the tangent loop. Where the face too narrow for it is beside an
//! edge it reached by running on, its failure does not say "this edge"; where the narrow face
//! is beside the picked edge, it does. Either way the edge is named as the Edges panel names
//! it, from the body the fillet is made on, and the panel's count says the fillet runs on. The
//! link is the session's own part.
use solid_engine::{DisplayWorker, Job, Mesh, MeshEngine};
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

/// The fillet row's failure as the part's history says it, and the panel's line of its edges:
/// the build's answer for the row, read on the body it is made on (N-340).
fn history_said(radius: f64, at: [f64; 3]) -> (Option<String>, String) {
    let (doc, id) = fillet(radius, at);
    let root = doc.roots().into_iter().find(|r| r.is_body()).unwrap().id;
    let history = doc.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    let edges = doc.finish_edges(id).unwrap();
    let input = history.rows.get(&edges.input).and_then(|r| r.mesh.as_deref());
    let row = &history.rows[&id];
    let answer = match (row.reason(), row.mesh.as_deref().and_then(|m| m.finish_runs.iter().find(|r| r.owner == id))) {
        (Some(_), _) => solid_model::FinishAnswer::Failed,
        (None, Some(run)) => solid_model::FinishAnswer::Ran(*run),
        (None, None) => solid_model::FinishAnswer::Waiting,
    };
    (row.reason().map(str::to_owned), edges.stored_words(input, answer))
}

/// The two straight top edges as the Edges panel names them on Mirror 1 (each is the one
/// edge between the top of Extrude 1 and the side along its sketch line).
const NEAR_EDGE: &str = "Extrude 1 edge (Line 1 / top)";
const FAR_EDGE: &str = "Extrude 1 edge (Line 2 / top)";
/// The tangent loop the fillet runs round: the two straight top edges and the two arcs.
const LOOP: &str = "4 edges, 215.398 mm in all";
/// What the panel says of a run the build did not make: the fillet failed (N-340).
const UNKNOWN: &str = "How far Fillet 1 runs on round the edges tangent to it is not known while Fillet 1 fails";

#[test]
fn a_fillet_that_runs_on_does_not_say_this_edge_of_an_edge_it_was_not_picked_on() {
    // r4 builds: the session's hand figure.
    let (doc, id) = fillet(4., NEAR);
    let round = build(&doc, id).unwrap();
    assert!((round.volume - 19598.262).abs() < 0.001, "{}", round.volume);
    // The build's answer for the row says how far it runs: the one edge picked, four rounded.
    assert!(matches!(round.finish_runs[..], [solid_engine::FinishRun { owner, picked: 1, edges: 4, length }] if owner == id && (length - 215.398).abs() < 5e-4), "{:?}", round.finish_runs);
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

#[test]
fn the_edge_the_narrow_face_is_beside_is_named_as_the_edges_panel_names_it() {
    let mut wrong = Vec::new();
    for radius in [5.5, 11.] {
        let need = format!("A {radius} mm fillet needs {radius} mm.");
        let (near, count) = history_said(radius, NEAR);
        let expect = format!("The face of Extrude 1 is 5 mm wide beside {FAR_EDGE}, which this fillet runs on to from the edge picked. {need}");
        if near.as_deref().is_none_or(|said| !said.ends_with(&expect)) {
            wrong.push(format!("r{radius} on the near edge: {near:?}, not ending {expect:?}"));
        }
        // The panel: what was picked, and that how far it runs on is not known, as it failed.
        let expect = format!("1 edge picked: {NEAR_EDGE}. {UNKNOWN}");
        if count != expect { wrong.push(format!("r{radius} near, the panel: {count:?}, not {expect:?}")); }
        let (far, count) = history_said(radius, FAR);
        let expect = format!("The face of Extrude 1 is 5 mm wide beside this edge, {FAR_EDGE}. {need}");
        if far.as_deref().is_none_or(|said| !said.ends_with(&expect)) {
            wrong.push(format!("r{radius} on the far edge: {far:?}, not ending {expect:?}"));
        }
        let expect = format!("1 edge picked: {FAR_EDGE}. {UNKNOWN}");
        if count != expect { wrong.push(format!("r{radius} far, the panel: {count:?}, not {expect:?}")); }
    }
    // r4 builds, and its panel says the loop it rounds.
    let (none, count) = history_said(4., NEAR);
    if none.is_some() { wrong.push(format!("r4 failed: {none:?}")); }
    if !count.ends_with(LOOP) { wrong.push(format!("r4, the panel: {count:?}")); }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
