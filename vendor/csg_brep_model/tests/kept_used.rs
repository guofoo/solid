//! A body that is read again and again stays kept while other recipes fill the worker.
use makepad_csg_brep_model::engine::Engine;
use makepad_csg_graph::{BoolMode, BrepEngine, BrepOp, BrepStep, Key};

fn key(n: u32) -> Key {
    let mut k = [0u8; 32];
    k[..4].copy_from_slice(&n.to_le_bytes());
    k
}

/// `count` unit cubes side by side from x = `x0`, joined one by one; keys from `base`.
fn row(base: u32, count: u32, x0: f64) -> Vec<BrepStep> {
    let mut steps = Vec::new();
    let mut joined: Option<Key> = None;
    for i in 0..count {
        let (cube, placed) = (key(base + 3 * i), key(base + 3 * i + 1));
        steps.push(BrepStep { key: cube, op: BrepOp::Box { size: [1.0; 3] }, inputs: vec![] });
        steps.push(BrepStep { key: placed, op: BrepOp::Place { at: [x0 + 2.0 * i as f64, 0., 0.], rotate: [0.; 3], scale: [1.; 3] }, inputs: vec![cube] });
        joined = Some(match joined {
            None => placed,
            Some(previous) => {
                let k = key(base + 3 * i + 2);
                steps.push(BrepStep { key: k, op: BrepOp::Boolean { mode: BoolMode::Union }, inputs: vec![previous, placed] });
                k
            }
        });
    }
    steps
}

#[test]
fn a_body_read_many_times_is_kept_past_the_body_budget() {
    let engine = Engine::default();
    let first = row(0, 2, 0.);
    let answer = first.last().unwrap().key;
    engine.measure(first.clone()).expect("the first recipe builds");
    // 5 + 44 kept steps, under the 64 bodies the worker keeps.
    engine.measure(row(10_000, 15, 10.)).expect("the second recipe builds");
    // The first recipe's body is read again and again: it is the newest in use.
    for _ in 0..20 {
        engine.bounds(first.clone()).expect("the first body's bounds");
    }
    // 29 more bodies: the worker lets go of the least recently used ones.
    engine.measure(row(20_000, 10, 100.)).expect("the third recipe builds");
    assert!(engine.built(&[answer]), "the body read most recently was let go before older ones");
}
