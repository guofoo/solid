//! The display worker's final answer for test bodies (AGENTS.md: a check that a body is exact
//! uses the display worker's final answer). Waits for the worker's completion up to
//! `tools/gate/hang-seconds` and names what it waited for if that runs out.
#![allow(dead_code)]
use solid_engine::{BuildError, DisplayWorker, Job, Mesh, Solid};
use std::collections::BTreeMap;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

fn hang_seconds() -> u64 {
    include_str!("../../../../tools/gate/hang-seconds")
        .trim()
        .parse()
        .unwrap()
}

/// One `DisplayWorker` reused across sequential jobs so its exact cache stays warm across
/// features of the same part, without spawning a new thread pair per body.
pub struct FinalSession {
    worker: DisplayWorker,
    wake: mpsc::Receiver<()>,
    revision: u64,
}

impl FinalSession {
    pub fn new() -> Self {
        let (send, wake) = mpsc::channel();
        let worker = DisplayWorker::new(move || {
            let _ = send.send(());
        });
        Self { worker, wake, revision: 0 }
    }

    /// The display worker's final answer for one solid.
    pub fn build(&mut self, solid: Solid, what: &str) -> Result<Arc<Mesh>, BuildError> {
        self.build_batch(vec![(what.to_string(), solid)])
            .into_iter()
            .next()
            .unwrap()
    }

    /// The display worker's final answer for each solid in `items`, returned in input order.
    pub fn build_batch(
        &mut self,
        items: Vec<(String, Solid)>,
    ) -> Vec<Result<Arc<Mesh>, BuildError>> {
        if items.is_empty() {
            return Vec::new();
        }
        self.revision += 1;
        let rev = self.revision;
        let count = items.len();
        let mut names = BTreeMap::new();
        let mut bodies = Vec::with_capacity(count);
        for (idx, (what, solid)) in items.into_iter().enumerate() {
            let id = idx as u64 + 1;
            names.insert(id, what);
            bodies.push((id, solid));
        }
        let hang = hang_seconds();
        let until = Instant::now() + Duration::from_secs(hang);
        self.worker.submit(Job { revision: rev, bodies });
        let mut results: Vec<Option<Result<Arc<Mesh>, BuildError>>> = vec![None; count];
        while !names.is_empty() {
            while self.worker.poll_retry().is_some() {}
            if let Some((built, last)) = self.worker.poll() {
                if !last || built.revision != rev {
                    continue;
                }
                for (id, result) in built.bodies {
                    if names.remove(&id).is_some() {
                        results[(id - 1) as usize] = Some(result);
                    }
                }
                continue;
            }
            if let Some(failure) = self.worker.take_failure() {
                let waiting: Vec<&str> = names.values().map(String::as_str).collect();
                panic!("the display worker stopped while building {waiting:?}: {failure}");
            }
            let remaining = until.saturating_duration_since(Instant::now());
            if self.wake.recv_timeout(remaining).is_err() {
                let waiting: Vec<&str> = names.values().map(String::as_str).collect();
                panic!("waited {hang} s for the display worker's final answer of {waiting:?}");
            }
        }
        results.into_iter().map(Option::unwrap).collect()
    }
}

/// The display worker's final answer for a single solid.
pub fn final_solid(solid: Solid, what: &str) -> Result<Arc<Mesh>, BuildError> {
    FinalSession::new().build(solid, what)
}
