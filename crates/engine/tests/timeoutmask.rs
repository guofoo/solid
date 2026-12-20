//! Late exact answers keep their own truth (N-475, N-557, laws T(a) and T(c)).
//! Separate integration test binary so process-global `exact_cost` counts run without
//! sibling thread noise (serialized by `COST_LOCK`).
//!
//! Deterministic post-attempt lateness checks live in `mesh_engine::tests` via
//! `BuildBudget::late_after_attempt`. These integration tests assert only what holds
//! on any machine regardless of speed: a kept body at zero allowance spends no kernel
//! work (counts), and across real allowances every build returns either its truth or
//! a timeout (never a third outcome, with no CPU-time scan and no time-ratio check).

use solid_engine::*;
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};
use std::time::Duration;

static COST_LOCK: Mutex<()> = Mutex::new(());

fn hang() -> Duration {
    Duration::from_secs(
        include_str!("../../../tools/gate/hang-seconds")
            .trim()
            .parse()
            .unwrap(),
    )
}

#[test]
fn kept_torus_reused_at_zero_allowance_keeps_exact_body_and_spends_no_kernel_work() {
    let _guard = COST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let torus = Solid::Torus { radius: 50., tube: 15. };
    let expected_vol = 2.0 * PI * PI * 50.0 * 15.0 * 15.0;

    let (kept, _) = exact_cost(|| MeshEngine::new().build_within(&torus, hang()));
    let kept = kept.unwrap();
    assert!(kept.exact);
    assert!((kept.volume - expected_vol).abs() < 1e-3, "{}", kept.volume);

    // With the exact torus held in `kept`, `for_command().build_within(&torus, Duration::ZERO)`
    // returns the kept body after the zero allowance. T(a) keeps it instead of discarding it
    // as timed out and spending kernel work again.
    let (reused, reuse_cost) =
        exact_cost(|| MeshEngine::for_command().build_within(&torus, Duration::ZERO));
    let reused = reused.expect("kept torus returning after zero allowance must not fail");
    assert!(
        reused.exact,
        "kept torus returning after zero allowance was discarded: {:?}",
        reused.approximation_reason()
    );
    assert!((reused.volume - expected_vol).abs() < 1e-3, "{}", reused.volume);
    assert!(Arc::ptr_eq(&kept, &reused), "expected kept torus Arc reuse without rebuild");
    assert_eq!(reuse_cost.booleans, 0);
    assert_eq!(reuse_cost.volume_integrals, 0);
    assert_eq!(reuse_cost.faces_integrated, 0);
    drop(kept);
}

#[test]
fn fresh_torus_across_allowances_returns_exact_body_or_timeout() {
    let _guard = COST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let torus = Solid::Torus { radius: 50., tube: 15. };
    let expected_vol = 2.0 * PI * PI * 50.0 * 15.0 * 15.0;

    for allow in [Duration::ZERO, Duration::from_millis(1), Duration::from_millis(5), hang()] {
        let mesh = MeshEngine::new()
            .build_within(&torus, allow)
            .expect("torus build must return Ok");
        if mesh.exact {
            assert!((mesh.volume - expected_vol).abs() < 1e-3, "allow={allow:?}: {}", mesh.volume);
            assert_eq!(mesh.approximation_reason(), None, "allow={allow:?}");
        } else {
            assert!(
                allow != hang(),
                "torus at hang allowance must be exact, got {:?}",
                mesh.approximation_reason()
            );
            assert!(
                mesh.exact_given_up().is_some(),
                "non-exact torus under allowance {allow:?} must be a timeout: {:?}",
                mesh.approximation_reason()
            );
        }
    }
}

#[test]
fn chamfer_refusal_across_allowances_returns_own_words_or_timeout() {
    let _guard = COST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let solid = Solid::Chamfer {
        solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
        size: 25.,
        edges: vec![[20., 10., 0.]],
    };
    let expected = "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.";

    for allow in [Duration::ZERO, Duration::from_millis(1), Duration::from_millis(5), hang()] {
        let err = MeshEngine::new().build_within(&solid, allow).unwrap_err();
        if err.message == expected {
            assert!(!err.gave_up_for_time(), "allow={allow:?}");
            assert_eq!(err.feature_refusal(), Some(FeatureRefusal::FinishWidth), "allow={allow:?}");
        } else {
            assert!(
                allow != hang(),
                "25 mm chamfer at hang allowance must keep its own refusal words, got {err}"
            );
            assert!(
                err.gave_up_for_time(),
                "unexpected refusal under allowance {allow:?}: {err}"
            );
        }
    }
}

#[test]
fn named_chamfer_refusal_across_allowances_returns_own_words_or_timeout() {
    let _guard = COST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut warm = MeshEngine::new();
    let plate = Solid::Box { size: [40., 20., 30.] }.tagged(NodeTag::new(1, "Plate"));
    let source = warm.build(&plate).unwrap();
    let at = [20., 10., 0.];
    let mut tag = NodeTag::new(2, "Chamfer");
    tag.picks = vec![source.edge_name(source.edge_at(at).unwrap() as usize)];
    let named_chamfer = Solid::Chamfer { solid: plate.into(), size: 25., edges: vec![at] }.tagged(tag);
    let expected = "The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.";

    for allow in [Duration::ZERO, Duration::from_millis(1), Duration::from_millis(5), hang()] {
        let err = MeshEngine::new().build_within(&named_chamfer, allow).unwrap_err();
        if err.message == expected {
            assert!(!err.gave_up_for_time(), "allow={allow:?}");
            assert_eq!(err.feature_refusal(), Some(FeatureRefusal::FinishWidth), "allow={allow:?}");
        } else {
            assert!(
                allow != hang(),
                "named 25 mm chamfer at hang allowance must keep its own refusal words, got {err}"
            );
            assert!(
                err.gave_up_for_time(),
                "unexpected error under allowance {allow:?}: {err}"
            );
        }
    }
}
