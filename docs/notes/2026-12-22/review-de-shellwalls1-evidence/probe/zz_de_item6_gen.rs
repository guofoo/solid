use solid_engine::{rounded_within, shown_step, MeshEngine, Plane3};
use solid_model::{Document, Shape, ShapeKind};
use std::time::Duration;

#[test]
fn de_make_item6_docs_and_check_large_box() {
    let dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-de/win";
    // 1. 20 x 24 x 12 Box mirrored to x = 1e7 (plane X = 5e6, keep = false)
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 24., depth: 12. });
        d.set_position(b, [0.; 3]);
        let m = d.mirror(b, Plane3::Yz, 5e6, false).unwrap();
        let _ = m;
        std::fs::write(format!("{dir}/pat_1e7_20.solid.unchecked"), d.to_json()).unwrap();
    }
    // 2. 0.4 x 24 x 12 Box mirrored to x = 1e7 (f32 ulp = 1.0 -> collapses to width 0!)
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 0.4, height: 24., depth: 12. });
        d.set_position(b, [0.; 3]);
        let _ = d.mirror(b, Plane3::Yz, 5e6, false).unwrap();
        std::fs::write(format!("{dir}/pat_1e7_thin.solid.unchecked"), d.to_json()).unwrap();
    }
    // 3. 20 x 24 x 12 Box mirrored to x = 1e8 (f32 ulp = 8.0 -> [99999990, 10000010] -> [99999992, 10000008], width 16 instead of 20!)
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 24., depth: 12. });
        d.set_position(b, [0.; 3]);
        let _ = d.mirror(b, Plane3::Yz, 5e7, false).unwrap();
        std::fs::write(format!("{dir}/pat_1e8_20.solid.unchecked"), d.to_json()).unwrap();
    }
    // 4. 4 x 24 x 12 Box mirrored to x = 1e8 (f32 ulp = 8.0 -> [99999998, 10000002] -> [100000000, 100000000], width 0!)
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 4., height: 24., depth: 12. });
        d.set_position(b, [0.; 3]);
        let _ = d.mirror(b, Plane3::Yz, 5e7, false).unwrap();
        std::fs::write(format!("{dir}/pat_1e8_thin.solid.unchecked"), d.to_json()).unwrap();
    }
    // 5. 20 x 24 x 12 Box mirrored to x = 2e8 (f32 ulp = 16.0 -> width 16 or 32)
    // Also check a 14 x 24 x 12 Box mirrored to x = 1e8 + 4: [100000000 - 3, 100000000 + 11] -> f32 [100000000, 100000008] width 8!
    // What about a 20 x 24 x 12 Box mirrored to x = 1e8 + 4 (so center = 100000004):
    // [99999994, 100000014] -> f32 [99999992, 100000016], width = 24!
    // What about a 20 x 24 x 12 Box mirrored to x = 5e8 (f32 ulp = 32 -> width 0, spacing 10 < 20, copies OVERLAP!!):
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 24., depth: 12. });
        d.set_position(b, [0.; 3]);
        let _ = d.mirror(b, Plane3::Yz, 2.5e8, false).unwrap();
        std::fs::write(format!("{dir}/pat_5e8_20.solid.unchecked"), d.to_json()).unwrap();
    }
    // Also check large ordinary Boxes within 100 m on trial!
    println!("=== LARGE BOXES WITHIN 100M (TRIAL) ===");
    for (side, dist) in [(2000., 1e5), (4000., 100.), (4000., 1e4), (5000., 100.)] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: side, height: side, depth: side });
        d.set_position(b, [0.; 3]);
        let solid = solid_engine::Solid::Placed {
            solid: Box::new(d.tagged_solid_of(b).unwrap()),
            position: [dist, 0., 0.],
            rotation: [0.; 3],
        };
        let m = MeshEngine::new().build_within(&solid, Duration::from_secs(120)).unwrap();
        let v = m.shown_volume(0.);
        println!("Box {side} at {dist} exact={} V={:.3} Ve={:.6e} Vw={:.3} step={}",
            m.exact, v.value, v.error, rounded_within(v.value, v.error), shown_step(v.error));
    }
}
