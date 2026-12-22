use solid_engine::{DisplayWorker, Job, Mesh, Solid};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// The body a window settles on for one revision, after every CPU allowance the
/// display worker grants (5, then 10, then 15 s). These Shells take 3.3 to 4.2 s of
/// CPU on a performance core and more than 5 s on an efficiency core, where a busy
/// machine schedules them, so the first allowance alone is not a fact about the code.
pub fn final_mesh(solid: Solid) -> Result<Arc<Mesh>,solid_engine::BuildError> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(1, solid)] });
    let deadline = Instant::now() + Duration::from_secs(include!("/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm/tools/gate/hang-seconds"));
    loop {
        while let Some((mut reply, finished)) = worker.poll() {
            if finished {
                return reply.bodies.pop().unwrap().1;
            }
        }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("waiting for the Shell preview or final exact-build reply");
    }
}
