use solid_engine::{rounded_within, shown_step, FacePick, MeshEngine};
use solid_model::{Axis, CombineMode, Document, PatternDirection, PatternKind, Shape, ShapeKind};
use std::time::Duration;

#[test]
fn de_pattern_roundtrip() {
    // Pattern out (+p along X, +p along Z via Grid -> 4 copies, only (1,1) at [p,0,p]),
    // Cut away copies at 0 -> wait, easier: Linear X by +p, Cut 0 -> only at [p,0,0],
    // then whole-body Linear X by -p -> copies at [p,0,0] and [0,0,0],
    // then Intersect with Box at [0,0,0] -> ONLY the round-tripped copy at [0,0,0]!
    // ZERO Solid::Placed, ZERO Solid::Mirror anywhere in the document!
    for p in [3.35e8, 1e9, 3e9, 1e10, 4.5848969577067345e10] {
        for grid in [false, true] {
            let mut d = Document::new();
            let b = d.add(ShapeKind::Box);
            d.set_shape(b, Shape::Box { width: 200., height: 240., depth: 120. });
            d.set_position(b, [0.; 3]);
            let faces = vec![
                FacePick { point: [20., 120., 20.], normal: [0., 1., 0.] },
                FacePick { point: [20., -120., 20.], normal: [0., -1., 0.] },
            ];
            let sh = d.shell_faces(b, 0.05, faces).unwrap();
            let pat1 = if !grid {
                d.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap()
            } else {
                d.pattern(sh, PatternKind::LinearGrid {
                    axis: Some(Axis::X), spacing: p, count: 2,
                    second: PatternDirection { axis: Axis::Z, spacing: p, count: 2 },
                }).unwrap()
            };
            let er0 = d.add(ShapeKind::Box);
            d.set_shape(er0, Shape::Box { width: 400., height: 400., depth: 400. });
            d.set_position(er0, [0., 0., 0.]);
            let mut only_far = d.combine(CombineMode::Cut, &[pat1, er0]).unwrap();
            if grid {
                // Also remove copies at [p,0,0] and [0,0,p] — or just shift by [-p, -p] directly!
                // Wait: shifting by [-p, -p] brings ONLY [p,0,p] to [0,0,0]! The others land at [0,-p], [-p,0], [-p,-p]!
                // So we don't even need to cut [p,0,0] or [0,0,p]!
                let _ = &mut only_far;
            }
            let pat2 = if !grid {
                d.pattern(only_far, PatternKind::Linear { axis: Axis::X, spacing: -p, count: 2 }).unwrap()
            } else {
                d.pattern(only_far, PatternKind::LinearGrid {
                    axis: Some(Axis::X), spacing: -p, count: 2,
                    second: PatternDirection { axis: Axis::Z, spacing: -p, count: 2 },
                }).unwrap()
            };
            assert!(d.set_whole_body(pat2, true));
            let keep0 = d.add(ShapeKind::Box);
            d.set_shape(keep0, Shape::Box { width: 400., height: 400., depth: 400. });
            d.set_position(keep0, [0., 0., 0.]);
            let back0 = d.combine(CombineMode::Intersect, &[pat2, keep0]).unwrap();
            if (p == 4.5848969577067345e10 || p == 1e10) && !grid {
                let path = format!("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/out/pat_roundtrip_{}.solid.unchecked", p as u64);
                std::fs::write(&path, d.to_json()).unwrap();
            }
            let saved = Document::from_json(&d.to_json()).unwrap();
            let solid = saved.tagged_solid_of(back0).unwrap();
            for (en, mut engine) in [("new", MeshEngine::new()), ("mesh", MeshEngine::mesh_only())] {
                match engine.build_within(&solid, Duration::from_secs(120)) {
                    Ok(m) => {
                        let v = m.shown_volume(0.);
                        let wr = rounded_within(v.value, v.error);
                        let st = shown_step(v.error);
                        let sz = m.shown_size(0.);
                        println!("pat_rt grid={grid} p={p:e} {en} exact={} V={:.6} Ve={:.6e} Vw={:.3} hand=7677.6 step={st} miss_steps={:.2} size=({:.1},{:.1},{:.1})",
                            m.exact, v.value, v.error, wr, (wr - 7677.6).abs() / st, sz[0].value, sz[1].value, sz[2].value);
                    }
                    Err(e) => println!("pat_rt grid={grid} p={p:e} {en} refused {:?}", e.message),
                }
            }
        }
    }
}
