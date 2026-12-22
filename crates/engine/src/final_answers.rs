//! Exercise the integration helpers inside the engine's unit tests, where we can
//! settle a real preview for any reason without a public fault switch.
use crate::{approximation::*, Built, Engine, Mesh, MeshEngine, Solid};
use std::{cell::Cell, panic::catch_unwind, sync::Arc};

#[path = "../tests/support/display.rs"]
mod display;
#[path = "../../model/tests/support/last_allowance.rs"]
mod last_allowance;

thread_local! {
    // Consumed once on the calling test thread, never on a worker thread.
    static NEXT: Cell<Option<Arc<Mesh>>> = const { Cell::new(None) };
}

pub(super) fn replacement() -> Option<Arc<Mesh>> {
    NEXT.take()
}

pub(super) fn substitute((mut built, done): (Built, bool)) -> (Built, bool) {
    if done {
        if let Some(mesh) = replacement() {
            built.bodies[0].1 = Ok(mesh);
        }
    }
    (built, done)
}

#[test]
fn a_final_answer_can_be_approximate_only_for_geometry() {
    use Approximation::*;
    let block = Solid::Box { size: [3.; 3] };
    let preview = MeshEngine::mesh_only().build(&block).unwrap();
    let mut misses = Vec::new();
    for reason in [
        TimedOut, Stuck, Watchdog, Panicked, WorkerStart, MeshOnly,
        WorkerStopped("The display refinement worker panicked".into()),
        WorkerStopped("The display refinement worker stopped".into()),
        TriangleBudget, Explained(TIMEOUT.into()),
    ] {
        let body = settled(preview.clone(), reason.clone());
        let geometry = matches!(reason, TriangleBudget | Explained(_));
        let helpers: [(&str, fn(Solid) -> Arc<Mesh>); 3] = [
            ("final_body", |s| display::final_body(1, s).unwrap()),
            ("final_mesh", display::final_mesh),
            ("LastAllowance", |s| last_allowance::LastAllowance::new().build(&s).unwrap()),
        ];
        for (name, build) in helpers {
            NEXT.set(Some(body.clone()));
            let result = catch_unwind(|| build(block.clone()));
            assert!(replacement().is_none(), "{name} did not take the injected answer");
            let passed = match result {
                Ok(mesh) => geometry && Arc::ptr_eq(&mesh, &body),
                Err(payload) => !geometry && payload.downcast_ref::<String>()
                    .is_some_and(|message| message.contains(reason.reason())),
            };
            eprintln!("{name} {reason:?} matched expectation = {passed}");
            if !passed { misses.push(format!("{name} {reason:?}")); }
        }
    }
    assert!(misses.is_empty(), "wrong final answers: {misses:?}");
}
