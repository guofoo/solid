//! The exact body's volume and area integrated again at accuracies of the caller's choosing,
//! for the tests that hold the window's digits to the truth (N-088). Not used by the app.
use crate::{MeshEngine, Solid};

/// One integral: volume (mm3), area (mm2), and the CPU it took on the kernel's thread (ns).
pub type Integral = (f64, f64, u64);

/// Builds `solid` exact as the display does, then integrates the accepted body once for each
/// of `accuracies`. An error when the body is not exact.
#[doc(hidden)]
pub fn integrate_exact(solid: &Solid, accuracies: Vec<f64>) -> Result<Vec<Integral>, String> {
    let mut engine = MeshEngine::new();
    if let Some(exact) = &mut engine.exact {
        exact.exchange_steps = Some(Vec::new());
    }
    let mesh = engine.build_within(solid, crate::mesh_engine::LAST_ALLOWANCE).map_err(|e| e.message)?;
    if !mesh.exact {
        return Err(format!("approximate: {}", mesh.approximation_reason().unwrap_or("no reason given")));
    }
    let exact = engine.exact.as_mut().ok_or("the exact engine is off")?;
    let steps = exact.exchange_steps.take().ok_or("the exact recipe is unavailable")?;
    exact
        .worker
        .read_body(steps, move |k, b| {
            use makepad_csg_brep_model::{cost::thread_cpu, query::volume_area};
            accuracies
                .iter()
                .map(|&a| {
                    let start = thread_cpu();
                    let (volume, area) = volume_area(k, b, a)?;
                    Ok((volume, area, thread_cpu().saturating_sub(start)))
                })
                .collect()
        })
        .map_err(|e| e.message)
}
