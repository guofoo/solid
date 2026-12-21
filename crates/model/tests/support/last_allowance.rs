//! A body's exact answer with the last allowance, in CPU time (decision N-638):
//! `MeshEngine::build_within(solid, 120 s)`, the allowance the display worker's final answer
//! has, without the worker. A busy machine runs a build on its efficiency cores, where an
//! exact build of 3 s of CPU takes 8 to 11 and passes the first allowance of 5 s that
//! `Engine::build` has. There is no preview pass and no thread to stop: a panic in the build
//! is the test's own.
#![allow(dead_code)]
use solid_engine::{BuildError, Mesh, MeshEngine, Solid};
use std::sync::Arc;
use std::time::Duration;

/// The engine's last allowance (`LAST_ALLOWANCE`, 120 s of CPU), written as other tests do.
pub const LAST: Duration = Duration::from_secs(120);

/// One engine kept across a test's builds, as the test's `MeshEngine` was, whose `build`
/// has the last allowance.
pub struct LastAllowance(MeshEngine);

impl LastAllowance {
    pub fn new() -> Self {
        Self(MeshEngine::new())
    }

    pub fn build(&mut self, solid: &Solid) -> Result<Arc<Mesh>, BuildError> {
        self.0.build_within(solid, LAST)
    }
}
