
#[cfg(test)]
mod review_probe3 {
    use super::*;
    use std::f64::consts::PI;
    fn hang() -> Duration { Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap()) }
    fn show(r: &Result<Arc<Mesh>, BuildError>) -> String {
        match r {
            Ok(m) if m.exact => format!("Ok(exact vol={:.6})", m.volume),
            Ok(m) => format!("Ok(approx {:?} given_up={})", m.approximation_reason(), m.exact_given_up().is_some()),
            Err(e) => format!("Err({:?} given_up={} {:?})", e.kind, e.gave_up_for_time(), e.message),
        }
    }
    fn named_recipes() -> Vec<(&'static str, Solid)> {
        let hole_seed = |shape: crate::HoleShape| Solid::Hole {
            solid: Box::new(Solid::Box { size: [40., 20., 30.] }),
            at: crate::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] },
            shape, diameter: 6., depth: Some(10.),
        };
        let repeat = |shape| crate::Repeat {
            operation: crate::RepeatOperation::Pattern { step: crate::PatternStep::Linear([15., 0., 0.]), count: 2 },
            position: [0.; 3], rotation: [0.; 3], whole_body: false, seed: Some(6),
        }.solid_for(hole_seed(shape).tagged(crate::NodeTag::new(6, "Hole 1")), Some(7)).unwrap();
        vec![
            ("repeated_straight_hole", repeat(crate::HoleShape::Straight)),
            ("repeated_counterbore", repeat(crate::HoleShape::Counterbore { diameter: 10., depth: 3. })),
            ("repeated_countersink", repeat(crate::HoleShape::Countersink { diameter: 10., angle: 90. })),
        ]
    }

    /// The place of resolve_timed_out's `Cancelled && expired && !stop()`: every placement of the
    /// budget's end by attempt count, and a budget spent before.
    #[test]
    fn probe3_named_budget_placements() {
        for (name, solid) in named_recipes() {
            assert!(solid.needs_pick_resolution(), "{name}");
            let truth = MeshEngine::new().build_named(&solid, None, hang(), &|| false);
            println!("PROBE3 {name} truth {}", show(&truth));
            let b = BuildBudget::already_expired(FIRST_ALLOWANCE, Approximation::TimedOut);
            println!("PROBE3 {name} already_expired {}", show(&MeshEngine::new().build_named_with_budget(&solid, None, &b, &|| false)));
            for k in 1..=8usize {
                let b = BuildBudget::late_after_attempts(hang(), Approximation::TimedOut, k);
                let r = MeshEngine::new().build_named_with_budget(&solid, None, &b, &|| false);
                println!("PROBE3 {name} late_after_attempts={k} expired_after={} {}", b.expired(), show(&r));
            }
        }
    }

    /// One pass: a late truth costs the kernel what a build in time costs (counts, not time).
    #[test]
    fn probe3_single_pass_counts() {
        let torus = Solid::Torus { radius: 50., tube: 15. };
        let chamfer = Solid::Chamfer { solid: Box::new(Solid::Box { size: [40., 20., 30.] }), size: 25., edges: vec![[20., 10., 0.]] };
        let fillet = Solid::Fillet { solid: Box::new(Solid::Box { size: [40., 20., 30.] }), radius: 3., edges: vec![[20., 10., 0.]] };
        let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Box { size: [40., 20., 30.] }),
            tools: vec![Solid::Cylinder { radius: 4., top_radius: 4., height: 40. }] };
        for (name, s) in [("torus", &torus), ("chamfer25", &chamfer), ("fillet3", &fillet), ("cut", &cut)] {
            let mut attempts_in_time = 0usize; let mut attempts_late = 0usize;
            let (a, ca) = crate::exact_cost(|| { let mut e = MeshEngine::new(); let p = e.build_preview(s, &|| false);
                let b = BuildBudget::new(hang()); let r = e.refine_with_budget(s, p, &b, &|| false); r });
            let _ = &mut attempts_in_time;
            let (l, cl) = crate::exact_cost(|| { let mut e = MeshEngine::new(); let p = e.build_preview(s, &|| false);
                let b = BuildBudget::late_after_attempts(hang(), Approximation::TimedOut, 1);
                let r = e.refine_with_budget(s, p, &b, &|| false);
                attempts_late = b.late_after_attempt.as_ref().map_or(99, |(c, _)| c.get()); r });
            println!("PROBE3 single_pass {name} in_time {} booleans={} integrals={} faces={} | late {} booleans={} integrals={} faces={} counter_left={attempts_late}",
                show(&a), ca.booleans, ca.volume_integrals, ca.faces_integrated, show(&l), cl.booleans, cl.volume_integrals, cl.faces_integrated);
        }
    }

    /// The dead-worker test's poisoning needs the bounds ask to miss a 5 ms wall wait: how far from 5 ms is it?
    #[test]
    fn probe3_poison_margin() {
        use makepad_csg_graph::BrepEngine;
        let heavy = Solid::Fillet { solid: Box::new(Solid::Box { size: [6., 30., 6.] }), radius: 1., edges: vec![] };
        let mut helper = MeshEngine::new();
        helper.exact.as_mut().unwrap().exchange_steps = Some(Vec::new());
        helper.build_within(&heavy, hang()).unwrap();
        let steps = helper.exact.as_mut().unwrap().exchange_steps.take().unwrap();
        let mut ms = Vec::new();
        for _ in 0..10 {
            let probe = MeshEngine::new();
            let ex = probe.exact.as_ref().unwrap();
            let t = std::time::Instant::now();
            let _ = BrepEngine::bounds(ex.worker(), steps.clone());
            ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        println!("PROBE3 poison_margin tier1 bounds wall ms (fresh worker, no budget): {ms:.2?}");
        let _ = PI;
    }
}
