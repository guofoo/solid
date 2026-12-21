use solid_engine::{DisplayWorker, Job, Mesh, Solid};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

#[path = "answer.rs"]
pub mod answer;

/// The final answer for a tagged body, including a possible geometric refusal.
pub fn final_body(id: u64, solid: Solid) -> Result<Arc<Mesh>, String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(id, solid)] });
    let deadline = Instant::now() + Duration::from_secs(include!("../../../../tools/gate/hang-seconds"));
    let answer = 'reply: loop {
        while let Some((mut reply, finished)) = worker.poll() {
            if finished {
                let (body, result) = reply.bodies.pop().expect("no body in the final answer");
                assert_eq!(body, id);
                break 'reply result;
            }
        }
        if let Some(why) = worker.take_failure() { panic!("the worker failed: {why}"); }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|e| panic!("waiting for the display worker's final body {id}: {e}"));
    };
    answer::display(&worker, &answer);
    answer.map_err(|e| e.message)
}

/// A Shell can exceed the first allowance on a busy machine. Take the worker's final answer.
#[allow(dead_code)]
pub fn final_mesh(solid: Solid) -> Arc<Mesh> {
    final_body(1, solid).expect("final Shell build failed")
}
