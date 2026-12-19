//! Late exact answers keep their own truth (N-475, laws T(a) and T(c)).
//! Separate integration test binary so `exact_cost` counts run without sibling thread noise.

use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

fn hang() -> Duration {
    Duration::from_secs(
        include_str!("../../../tools/gate/hang-seconds")
            .trim()
            .parse()
            .unwrap(),
    )
}

#[test]
fn repeated_named_hole_keeps_its_work_when_its_stock_returns_late() {
    let stock = Solid::Box { size: [40., 20., 30.] };
    let hole = Solid::Hole {
        solid: Box::new(stock.clone()),
        at: FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
        shape: HoleShape::Straight,
        diameter: 6.,
        depth: Some(10.),
    };
    let row = Repeat {
        operation: RepeatOperation::Pattern {
            step: PatternStep::Linear([15., 0., 0.]),
            count: 2,
        },
        position: [0.; 3],
        rotation: [0.; 3],
        whole_body: false,
        seed: Some(6),
    }
    .solid_for(hole.tagged(NodeTag::new(6, "Hole 1")), Some(7))
    .unwrap();

    // Baseline single-pass exact build and its work counts.
    let (baseline, base_cost) = exact_cost(|| MeshEngine::new().build_within(&row, hang()));
    let baseline = baseline.unwrap();
    assert!(baseline.exact);
    let expected_vol = 40. * 20. * 30. - 2. * PI * 9. * 10.;
    assert!((baseline.volume - expected_vol).abs() < 1e-3, "{}", baseline.volume);
    let base_count = baseline.hole_counts.iter().find(|c| c.owner == 7).unwrap();
    assert_eq!((base_count.cut, base_count.of), (2, 2));

    // Hold the exact stock in `kept`, then check `for_command().build_within(&row, Duration::ZERO)`:
    // `bindings.prepare` finds the kept stock after the zero allowance. With T(a), it keeps it
    // instead of retiring the worker and spending another full exact build.
    let kept_stock = MeshEngine::new().build_within(&stock, hang()).unwrap();
    assert!(kept_stock.exact);
    let (cmd_answer, cmd_cost) = exact_cost(|| MeshEngine::for_command().build_within(&row, Duration::ZERO));
    let cmd_answer = cmd_answer.expect("kept stock returning after zero allowance must not time out");
    let cmd_count = cmd_answer.hole_counts.iter().find(|c| c.owner == 7).unwrap();
    assert_eq!((cmd_count.cut, cmd_count.of), (2, 2));
    assert_eq!(cmd_cost.booleans, 0, "reused kept stock should spend zero kernel booleans (baseline={})", base_cost.booleans);
    assert_eq!(cmd_cost.faces_integrated, 0, "reused kept stock should integrate zero faces (baseline={})", base_cost.faces_integrated);
    drop(kept_stock);
}

#[test]
fn late_chamfer_refusal_does_not_report_gave_up_for_time_at_the_command_door() {
    let solid = Solid::Chamfer {
        solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
        size: 25.,
        edges: vec![[20., 10., 0.]],
    };
    let (truth, cost) = exact_cost(|| MeshEngine::new().build_within(&solid, hang()));
    let expected = truth.unwrap_err();
    assert_eq!(expected.feature_refusal(), Some(FeatureRefusal::FinishWidth));
    assert_eq!(expected.message, "The face is 20 mm wide beside this edge. A 25 mm chamfer needs 25 mm.");

    // Scan allowances across the refusal's own counted CPU so the stop lands after the last
    // checkpoint: the refusal must return its own sentence with !gave_up_for_time() so
    // `app/src/finish.rs` refuses the command instead of inserting a row.
    let mut saw_own_words = false;
    for step in 1..=12u32 {
        let allow = cost.cpu.mul_f64(f64::from(step) / 12.0);
        let err = MeshEngine::new().build_within(&solid, allow).unwrap_err();
        if err.message == expected.message {
            assert!(!err.gave_up_for_time());
            assert_eq!(err.feature_refusal(), Some(FeatureRefusal::FinishWidth));
            saw_own_words = true;
        } else {
            assert!(err.gave_up_for_time(), "unexpected refusal under tight allowance {allow:?}: {err}");
        }
    }
    assert!(saw_own_words, "expected the 25 mm chamfer refusal to return its own words");
}
