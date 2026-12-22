//! A retained preview can be a legitimate geometric answer. An interrupted
//! evaluation cannot establish a measurement, a name or even an expected refusal.
use solid_engine::{BuildError, DisplayWorker, Mesh};
use std::sync::Arc;

pub fn check(answer: &Result<Arc<Mesh>, BuildError>) {
    let failure = match answer {
        Ok(mesh) => mesh.exact_build_failure(),
        Err(error) => error.exact_build_failure(),
    };
    if let Some(why) = failure {
        panic!("the exact build failed: {why}");
    }
}

#[allow(dead_code)]
pub fn display(worker: &DisplayWorker, answer: &Result<Arc<Mesh>, BuildError>) {
    // Take the failure after polling even if the worker returned a body (N-638).
    if let Some(why) = worker.take_failure() {
        panic!("the worker failed: {why}");
    }
    check(answer);
    if worker.stopped() {
        let why = answer
            .as_ref()
            .err()
            .map_or("no final answer", |e| e.message.as_str());
        panic!("the display worker stopped: {why}");
    }
}
