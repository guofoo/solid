use solid_engine::{DisplayWorker, Job, Mesh, Solid};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Some shells spend the first exact attempt's CPU allowance. Check the body
/// the window settles on after all allowed attempts for this one revision.
pub fn final_mesh(solid: Solid) -> Arc<Mesh> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(1, solid)] });
    let deadline = Instant::now() + Duration::from_secs(include!("../../../../tools/gate/hang-seconds"));
    loop {
        while let Some((mut reply, finished)) = worker.poll() {
            if finished {
                return reply.bodies.pop().unwrap().1.expect("final Shell build failed");
            }
        }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("waiting for the Shell preview or final exact-build reply");
    }
}
