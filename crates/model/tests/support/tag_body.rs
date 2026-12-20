//! Take the same final answer as the window, after any preview or retry.
use solid_engine::{DisplayWorker, Job, Mesh};
use solid_model::{Document, ItemId};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

pub fn final_body(d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let solid = d.tagged_solid_of(id).ok_or("no solid")?;
    let hang = include_str!("../../../../tools/gate/hang-seconds").trim().parse().unwrap();
    let until = Instant::now() + Duration::from_secs(hang);
    let (send, wake) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = send.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(id, solid)] });
    let answer = loop {
        if let Some((built, last)) = worker.poll() {
            if !last { continue; }
            let (body, result) = built.bodies.into_iter().next().ok_or("no body in the answer")?;
            assert_eq!(body, id);
            break result.map_err(|e| e.message);
        }
        if let Some(why) = worker.take_failure() { panic!("the worker failed: {why}"); }
        wake.recv_timeout(until.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|e| panic!("waiting for the display worker's final body {id}: {e}"));
    };
    // A stopped worker answers the waiting body with its preview, marked approximate
    // (N-638): that is no final answer, so the failure is asked after the loop as well.
    if let Some(why) = worker.take_failure() { panic!("the worker failed: {why}"); }
    answer
}
