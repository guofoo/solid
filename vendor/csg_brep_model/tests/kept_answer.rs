//! A read of a kept body builds nothing again, however many steps its recipe has.
//! One test: the cost counts are the process's.
use makepad_csg_brep_model::{cost, engine::Engine};
use makepad_csg_graph::{BoolMode, BrepEngine, BrepOp, BrepStep};

#[test]
fn a_kept_body_is_read_without_rebuilding_the_steps_the_worker_let_go() {
    let engine = Engine::default();
    // Seventy cubes side by side, joined one by one: 139 steps, over the 64 bodies kept.
    let mut steps = Vec::new();
    let key = |n: u32| { let mut k = [0u8; 32]; k[..4].copy_from_slice(&n.to_le_bytes()); k };
    let mut joined = None;
    for i in 0..70u32 {
        let cube = key(2 * i);
        steps.push(BrepStep { key: key(1000 + i), op: BrepOp::Box { size: [1.0; 3] }, inputs: vec![] });
        steps.push(BrepStep { key: cube, op: BrepOp::Place { at: [2.0 * i as f64, 0., 0.], rotate: [0.; 3], scale: [1.; 3] }, inputs: vec![key(1000 + i)] });
        joined = Some(match joined {
            None => cube,
            Some(previous) => {
                let k = key(2 * i + 1);
                steps.push(BrepStep { key: k, op: BrepOp::Boolean { mode: BoolMode::Union }, inputs: vec![previous, cube] });
                k
            }
        });
    }
    let first = engine.measure(steps.clone()).expect("the cubes join");
    assert!((first.volume - 70.).abs() < 1e-6, "{}", first.volume);
    cost::enable(true);
    let _ = cost::take();
    let (lo, hi) = engine.bounds(steps.clone()).expect("the bounds of the kept body");
    let mesh = engine.mesh(steps.clone(), 0.05, None).expect("a mesh of the kept body");
    let counts = cost::take();
    cost::enable(false);
    assert_eq!((lo[0], hi[0]), (-0.5, 138.5));
    assert!(!mesh.triangles.is_empty());
    assert!(counts.keys().all(|stage| !stage.starts_with("step.")), "steps built again: {counts:?}");
}
