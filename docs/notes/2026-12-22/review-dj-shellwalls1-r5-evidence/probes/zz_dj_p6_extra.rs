//! Step 6 extra (far Boolean welding silent wrong figures at sketch limit 1e8) + Step 4 disjoint circular-of-linear Pattern.
use solid_engine::{rounded_within, shown_step, Mesh, MeshEngine, Outline, PatternStep, Plane, Solid};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::time::Duration;

fn emit(tag: &str, s: &Solid, hand_v: f64, hand_a: f64) {
    for (en, engine) in [("new", MeshEngine::new as fn() -> MeshEngine), ("mesh", MeshEngine::mesh_only)] {
        match engine().build_within(s, Duration::from_secs(120)) {
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                let vw = rounded_within(v.value, v.error);
                let vs = shown_step(v.error);
                let aw = rounded_within(a.value, a.error);
                let a_s = shown_step(a.error);
                let v_bad = (vw - hand_v).abs() > vs + 1e-9;
                let a_bad = (aw - hand_a).abs() > a_s + 1e-9;
                let mark = if v_bad || a_bad { "WRONG_SILENT" } else { "OK" };
                println!("{mark} {tag} [{en}] exact={} V={vw} (raw={:.6} hand={hand_v} step={vs}) A={aw} (raw={:.3} hand={hand_a} step={a_s})", m.exact, v.value, a.value);
            }
            Err(e) => println!("REFUSED {tag} [{en}]: {}", e.message),
        }
    }
}

#[test]
fn step6_silent_welding_and_step4_circ_pat() {
    let x0 = 99_999_900.0_f64;

    // 1. Cut at 1e8 leaving a 0.05 mm wall (stock spans 0..1e8 so boolean_in_stock_frame does not shift):
    //    b0 at [0,0,10] (20x20x20, V=8000, A=2400) union e1 at [x0..x0+20] x [-10..10] x [0..20] (V=8000, A=2400)
    //    cut with e2 at [x0+0.05..x0+25] x [-10..10] x [0..20] -> leaves a 0.05x20x20 wall (V=20, A=804) + b0 (V=8000, A=2400)
    //    Hand: V = 8020, A = 3204!
    {
        let mut d = Document::new();
        let b0 = d.add(ShapeKind::Box);
        d.set_shape(b0, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(b0, [0., 0., 10.]);
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [x0 + 10., 0.], size: [20., 20.] }).unwrap();
        let e1 = d.extrude(s1, 20.).unwrap();
        let stock = d.combine(CombineMode::Union, &[b0, e1]).unwrap();
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [x0 + 12.525, 0.], size: [24.95, 20.] }).unwrap();
        let e2 = d.extrude(s2, 20.).unwrap();
        let cut = d.combine(CombineMode::Cut, &[stock, e2]).unwrap();
        let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(cut).unwrap();
        emit("S6_CUT_SPAN_WALL005", &solid, 8020., 3204.);
    }

    // 2. Two bodies 0.05 mm apart at 1e8, CUT where tool overlaps one body by 1 mm and misses the other by 0.05 mm:
    //    Stock = b0 (at 0, 20x20x20, V=8000) union e1 ([x0..x0+20] x [-10..10] x [0..20], V=8000)
    //    Tool = e2 ([x0+20.05..x0+40.05] x [-10..10] x [0..20]) — completely disjoint!
    //    What if Stock = b0 + e1, and Tool overlaps b0 by 5 mm and sits 0.05 mm from e1?
    //    Even simpler: Union of stock (b0 at 0 + e1 at [x0..x0+20]x[-10..10]) with e2 at [x0+10..x0+30]x[10.05..30.05] (0.05 mm Y-gap!)
    //    AND a small bridge overlapping by 2x2x20? Better: one L-shaped sketch e2 that overlaps e1 on X=[x0..x0+5], Y=[-10..10] (overlap 5x20x20=2000)
    //    and has a parallel arm 0.05 mm away from e1 at X=[x0+20.05..x0+30.05], Y=[-10..10] (gap 0.05x20x20=20)!
    //    Wait: even simpler! e1 at [x0..x0+20]x[-10..10]x[0..20] (V=8000), e2 at [x0+20.05..x0+40.05]x[-10..10]x[0..20] (V=8000)
    //    BOTH in stock (b0 at 0, V=8000), union with e3 overlapping b0 by 10x20x20 (V_overlap=4000) AND e2!
    //    Wait: Union of [stock=(b0 union e1), tool=(t0_overlapping_b0 union e2_at_0.05_from_e1)]:
    //      stock V = 16000, tool V = 16000, true union V = 16000 + 16000 - 4000 = 28000 (well inside [16000, 32000]!).
    //      Welding the 0.05 mm gap between e1 and e2 adds +20 mm3 -> 28020, which STILL passes allowed_volume [16000, 32000]!
    {
        let mut d = Document::new();
        let b0 = d.add(ShapeKind::Box);
        d.set_shape(b0, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(b0, [0., 0., 10.]);
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [x0 + 10., 0.], size: [20., 20.] }).unwrap();
        let e1 = d.extrude(s1, 20.).unwrap();
        let stock = d.combine(CombineMode::Union, &[b0, e1]).unwrap();

        let t0 = d.add(ShapeKind::Box);
        d.set_shape(t0, Shape::Box { width: 20., height: 20., depth: 20. });
        d.set_position(t0, [10., 0., 10.]); // overlaps b0 by 10x20x20 = 4000 mm3 -> union of b0+t0 is 30x20x20 (V=12000, A=3200)
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [x0 + 30.05, 0.], size: [20., 20.] }).unwrap();
        let e2 = d.extrude(s2, 20.).unwrap();
        let tool = d.combine(CombineMode::Union, &[t0, e2]).unwrap();

        let u = d.combine(CombineMode::Union, &[stock, tool]).unwrap();
        let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(u).unwrap();
        // True V = 12000 + 8000 + 8000 = 28000; true A = 3200 + 2400 + 2400 = 8000
        emit("S6_UNION_SPAN_GAP005_SILENT", &solid, 28000., 8000.);
    }

    // 3. Disjoint Circular-of-Linear Pattern (Step 4 4W2 fix):
    let box_v = 200. * 240. * 120.;
    for p in [1e5_f64, 1e7, 1e8, 1e9] {
        let b = Solid::Box { size: [200., 240., 120.] };
        let p1 = Solid::Pattern { solid: Box::new(b), step: PatternStep::Linear([p, 0., 0.]), count: 2 };
        let p3 = Solid::Pattern {
            solid: Box::new(p1),
            step: PatternStep::Circular { degrees: [0., 0., 37.], center: [0., 500., 0.] },
            count: 2,
        };
        if let Ok(m) = MeshEngine::new().build_within(&p3, Duration::from_secs(120)) {
            let ve = m.shown_volume(0.).error;
            let mv = (m.shown_volume(0.).value - 4. * box_v).abs();
            println!("4W2_CIRC_OF_LIN_DISJOINT p={p:e} exact={} mv={mv:.3e} ve={ve:.3e} share={:.4}", m.exact, mv / ve);
        }
    }
}
