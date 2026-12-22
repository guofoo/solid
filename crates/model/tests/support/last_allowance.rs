//! A body's exact answer with the last allowance, in CPU time (decision N-638):
//! No display worker is started. For recipes without picks to resolve, build_within
//! builds a preview first and can return it even after a guarded exact call panics.
#![allow(dead_code)]
use solid_engine::{BuildError, Mesh, MeshEngine, Solid, LAST_ALLOWANCE};
use std::sync::Arc;

#[path = "../../../engine/tests/support/answer.rs"]
mod answer;

/// One engine kept across a test's builds, as the test's `MeshEngine` was, whose `build`
/// has the last allowance.
pub struct LastAllowance(MeshEngine);

impl LastAllowance {
    pub fn new() -> Self {
        Self(MeshEngine::new())
    }

    pub fn build(&mut self, solid: &Solid) -> Result<Arc<Mesh>, BuildError> {
        let result = self.0.build_within(solid, LAST_ALLOWANCE);
        answer::check(&result);
        result
    }
}
