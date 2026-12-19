//! Late exact answers keep their own truth (N-475, laws T(a) and T(c)).
//! Separate integration test binary so process-global `exact_cost` counts run without
//! sibling thread noise (serialized by `COST_LOCK`).

use solid_engine::*;
use std::f64::consts::PI;
use std::sync::Mutex;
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

    let (kept, base_cost) = exact_cost(|| MeshEngine::new().build_within(&torus, hang()));
    let kept = kept.unwrap();
    assert!(kept.exact);
    assert!((kept.volume - expected_vol).abs() < 1e-3, "{}", kept.volume);
    assert!(!base_cost.cpu.is_zero(), "baseline should spend CPU building torus: {base_cost:?}");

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
    assert_eq!(reuse_cost.booleans, 0);
    assert_eq!(reuse_cost.volume_integrals, 0);
    assert_eq!(reuse_cost.faces_integrated, 0);
    assert!(
        reuse_cost.cpu < base_cost.cpu,
        "reused kept torus CPU ({:?}) should stay below fresh exact build ({:?})",
        reuse_cost.cpu,
        base_cost.cpu
    );
    drop(kept);
}

#[test]
fn fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu() {
    let _guard = COST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let torus = Solid::Torus { radius: 50., tube: 15. };
    let expected_vol = 2.0 * PI * PI * 50.0 * 15.0 * 15.0;

    // Measure fresh uncached exact-only CPU by subtracting mesh preview CPU
    // (counted in work, not wall clock; N-078).
    let (baseline, base_cost) = exact_cost(|| MeshEngine::new().build_within(&torus, hang()));
    let baseline = baseline.unwrap();
    assert!(baseline.exact);
    assert!((baseline.volume - expected_vol).abs() < 1e-3, "{}", baseline.volume);
    drop(baseline);
    let (_, preview_cost) = exact_cost(|| MeshEngine::mesh_only().build(&torus));
    let exact_base = base_cost.cpu.saturating_sub(preview_cost.cpu);

    // Scan allowances strictly below the torus's own exact CPU (40%..90%): when the torus
    // finishes after its last checkpoint and past the allowance, T(a) keeps the finished
    // exact body instead of discarding it as timed out.
    let mut saw_late_exact = false;
    for step in 8..=18u32 {
        let allow = exact_base.mul_f64(f64::from(step) / 20.0);
        let (res, step_cost) = exact_cost(|| MeshEngine::new().build_within(&torus, allow));
        let mesh = res.expect("torus build must return Ok");
        if mesh.exact {
            assert!((mesh.volume - expected_vol).abs() < 1e-3, "{}", mesh.volume);
            assert_eq!(mesh.approximation_reason(), None);
            let step_exact = step_cost.cpu.saturating_sub(preview_cost.cpu);
            if step_exact > allow.mul_f64(1.05) {
                saw_late_exact = true;
            }
        } else {
            assert!(
                mesh.exact_given_up().is_some(),
                "non-exact torus under tight allowance must be a timeout: {:?}",
                mesh.approximation_reason()
            );
        }
    }
    assert!(
        saw_late_exact,
        "expected fresh torus to keep its exact body when finishing past its allowance (exact_base={exact_base:?}, base={base_cost:?})"
    );
}

#[test]
fn late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door() {
    let _guard = COST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let solid = Solid::Chamfer {
        solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
        size: 25.,
        edges: vec![[20., 10., 0.]],
    };
    let (truth, cost) = exact_cost(|| MeshEngine::new().build_within(&solid, hang()));
    let expected = truth.unwrap_err();
    assert_eq!(expected.feature_refusal(), Some(FeatureRefusal::FinishWidth));
    assert_eq!(
        expected.message,
        "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm."
    );

    // At the command door (`app/src/finish.rs` checks `err.gave_up_for_time()`),
    // scanning allowances below the refusal's own CPU must keep the refusal's own
    // words with `!gave_up_for_time()` whenever the refusal finishes after the deadline.
    let mut saw_late_own_words = false;
    for step in 1..=24u32 {
        let allow = cost.cpu.mul_f64(f64::from(step) / 24.0);
        let (res, step_cost) = exact_cost(|| MeshEngine::new().build_within(&solid, allow));
        let err = res.unwrap_err();
        if err.message == expected.message {
            assert!(!err.gave_up_for_time());
            assert_eq!(err.feature_refusal(), Some(FeatureRefusal::FinishWidth));
            if step_cost.cpu > allow.mul_f64(1.05) {
                saw_late_own_words = true;
            }
        } else {
            assert!(
                err.gave_up_for_time(),
                "unexpected refusal under tight allowance {allow:?}: {err}"
            );
        }
    }
    assert!(
        saw_late_own_words,
        "expected the 25 mm chamfer refusal to return its own words after spending past its allowance"
    );
}

#[test]
fn build_named_late_refusal_keeps_own_words_instead_of_timeout() {
    // Holds `resolve_timed_out` in `build_named` (`mesh_engine.rs:356-361`, N-475 / N-505).
    let _guard = COST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut warm = MeshEngine::new();
    let plate = Solid::Box { size: [40., 20., 30.] }.tagged(NodeTag::new(1, "Plate"));
    let source = warm.build(&plate).unwrap();
    let at = [20., 10., 0.];
    let mut tag = NodeTag::new(2, "Chamfer");
    tag.picks = vec![source.edge_name(source.edge_at(at).unwrap() as usize)];
    let named_chamfer = Solid::Chamfer { solid: plate.into(), size: 25., edges: vec![at] }.tagged(tag);

    let expected = "The face of Plate is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.";
    let (base_res, base_cost) = exact_cost(|| MeshEngine::new().build_within(&named_chamfer, hang()));
    let base_err = base_res.unwrap_err();
    assert_eq!(base_err.feature_refusal(), Some(FeatureRefusal::FinishWidth));
    assert_eq!(base_err.message, expected);

    let mut saw_late_own_words = false;
    for step in 1..=32u32 {
        let allow = base_cost.cpu.mul_f64(f64::from(step) / 32.0);
        let (res, step_cost) = exact_cost(|| MeshEngine::new().build_within(&named_chamfer, allow));
        let err = res.unwrap_err();
        if err.message == expected {
            assert!(!err.gave_up_for_time());
            assert_eq!(err.feature_refusal(), Some(FeatureRefusal::FinishWidth));
            if step_cost.cpu > allow.mul_f64(1.05) {
                saw_late_own_words = true;
            }
        } else {
            assert!(err.gave_up_for_time(), "unexpected error at step {step}: {err}");
        }
    }
    assert!(
        saw_late_own_words,
        "expected named 25 mm chamfer refusal to keep its own words after spending past its allowance (base={base_cost:?})"
    );
}
