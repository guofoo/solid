//! What an exact build cost, in counts and CPU time, for a test or a tool that measures
//! speed without a clock (N-078).

use makepad_csg_brep_model::cost;
use std::time::Duration;

/// Counts and CPU of the exact work done while [`exact_cost`] ran, in this process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExactCost {
    /// Kernel booleans (each with its acceptance check).
    pub booleans: u64,
    /// Volume integrals of whole bodies (acceptance checks, display, measures).
    pub volume_integrals: u64,
    /// Faces those integrals went over.
    pub faces_integrated: u64,
    /// The CPU of every thread of the process.
    pub cpu: Duration,
}

/// Runs `f` with the kernel's cost stages counted. The counts are the process's: run it
/// in a test binary of its own, one case after another.
pub fn exact_cost<T>(f: impl FnOnce() -> T) -> (T, ExactCost) {
    let was = cost::enabled();
    cost::enable(true);
    let _ = cost::take();
    let start = cost::process_cpu();
    let value = f();
    let cpu = Duration::from_nanos(cost::process_cpu().saturating_sub(start));
    let totals = cost::take();
    cost::enable(was);
    let tally = |name: &str| totals.get(name).copied().unwrap_or_default();
    let volumes = [tally("query.volume"), tally("query.volume_centre")];
    (value, ExactCost {
        booleans: tally("boolean.kernel").calls,
        volume_integrals: volumes.iter().map(|t| t.calls).sum(),
        faces_integrated: volumes.iter().map(|t| t.items).sum(),
        cpu,
    })
}
