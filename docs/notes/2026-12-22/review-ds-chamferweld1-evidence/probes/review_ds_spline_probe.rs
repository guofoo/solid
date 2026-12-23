//! Review DS Item 4 probe: exact bodies with spline edges (cylinder intersections,
//! oblique/arc lofts, single closed edges, etc.) chamfered near/at/over width.
use makepad_csg_brep_model::engine::Engine;
use makepad_csg_cad::{Shape, Sketch};
use makepad_csg_graph::edges::{EdgeFilter, EdgeSel};
use makepad_csg_graph::{BoolMode, BrepOp, BrepStep, LoftSection, Plane as GPlane};
use solid_engine::{MeshEngine, Outline, Plane, Segment, Solid};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

fn key(n: u64) -> [u8; 32] {
    let mut k = [0u8; 32];
    k[..8].copy_from_slice(&n.to_le_bytes());
    k
}

#[test]
fn item4_spline_edge_failures() {
    let tag = std::env::var("REVIEW_DS_TAG").unwrap_or_else(|_| "trial".to_string());
    let dir = PathBuf::from("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-ds/tables");
    let _ = fs::create_dir_all(&dir);
    let mut f = File::create(dir.join(format!("{tag}-item4-spline.tsv"))).unwrap();
    writeln!(f, "case\troute\traw_v\tv_err\tsentence").unwrap();

    // 1. Exact box cut by tilted cylinder (produces 3D BSpline intersection curves on adjacent faces!),
    // leaving a narrow 2 mm face beside the chamfered edge, chamfered near/at/over width!
    for &s in &[1.0, 1.99995, 1.99999, 2.0, 2.00001, 2.00005, 2.5] {
        let bx = Solid::Box { size: [30., 20., 10.] }; // [-15,15] x [-10,10] x [-5,5]
        // Tilted cylinder (axis rotated 30° about X) passing through (0, 0, 5) with radius 4:
        // Wait: cut on top face y=10? Better: cylinder along Y tilted 20° around Z at x=15, z=5 with radius 8
        // so it leaves a curved BSpline intersection on face x=15!
        let cyl = Solid::Placed {
            solid: Box::new(Solid::Cylinder { radius: 6.0, top_radius: 6.0, height: 40. }),
            position: [15., 0., 5.],
            rotation: [15., 0., 0.],
        };
        let cut = Solid::Boolean { mode: solid_engine::BoolMode::Difference, a: Box::new(bx), tools: vec![cyl] };
        let ch = Solid::Chamfer { solid: Box::new(cut), size: s, edges: vec![[15., 0., -5.]] };
        let res = MeshEngine::new().build_within(&ch, Duration::from_secs(120));
        match res {
            Ok(m) => {
                let r = if m.exact { "exact" } else { "about" };
                let v = m.shown_volume(0.);
                let msg = m.approximation_reason().unwrap_or("-").replace('\n', " ");
                writeln!(f, "tilted_cyl_box_s{s}\t{r}\t{:.12}\t{:.12}\t{msg}", m.volume, v.error).unwrap();
            }
            Err(e) => {
                writeln!(f, "tilted_cyl_box_s{s}\tfailed\t-\t-\t{}", e.message.replace('\n', " ")).unwrap();
            }
        }
    }

    // 2. Two crossing cylinders (3D BSpline intersection curve!), chamfer top rim near/at/over distance to cross-bore!
    for &s in &[0.5, 1.99995, 1.99999, 2.0, 2.00001, 2.00005, 2.5] {
        let c1 = Solid::Cylinder { radius: 10., top_radius: 10., height: 20. }; // y in [-10, 10]
        // Cross cylinder along X centered at y = 4, radius 4 -> top of cross-bore is at y = 8, so 2.0 mm below top rim y = 10!
        let c2 = Solid::Placed {
            solid: Box::new(Solid::Cylinder { radius: 4.0, top_radius: 4.0, height: 30. }),
            position: [0., 4., 0.],
            rotation: [0., 0., 90.],
        };
        let cut = Solid::Boolean { mode: solid_engine::BoolMode::Difference, a: Box::new(c1), tools: vec![c2] };
        let ch = Solid::Chamfer { solid: Box::new(cut), size: s, edges: vec![[0., 10., 10.]] };
        let res = MeshEngine::new().build_within(&ch, Duration::from_secs(120));
        match res {
            Ok(m) => {
                let r = if m.exact { "exact" } else { "about" };
                let v = m.shown_volume(0.);
                let msg = m.approximation_reason().unwrap_or("-").replace('\n', " ");
                writeln!(f, "cross_cyl_s{s}\t{r}\t{:.12}\t{:.12}\t{msg}", m.volume, v.error).unwrap();
            }
            Err(e) => {
                writeln!(f, "cross_cyl_s{s}\tfailed\t-\t-\t{}", e.message.replace('\n', " ")).unwrap();
            }
        }
    }

    // 3. Direct facade Loft (circle-to-circle shifted -> oblique cone with BSpline/elliptic edges, AND stadium/rect-to-rect loft)
    let engine = Engine::default();
    let stop = || false;
    let mut nk = 100u64;
    // 3A: Loft between two shifted circles (oblique frustum) chamfered near/at/over slant height!
    for &s in &[1.0, 1.99999, 2.0, 2.00001, 2.5] {
        let k1 = key(nk); nk += 1;
        let k2 = key(nk); nk += 1;
        let s1 = Sketch::new(vec![Shape::Circle { center: [0., 0.], r: 10. }]);
        let s2 = Sketch::new(vec![Shape::Circle { center: [2., 0.], r: 8. }]);
        let loft = BrepStep {
            key: k1,
            op: BrepOp::Loft {
                plane: GPlane::Xy,
                sections: vec![
                    LoftSection { sketch: s1, at: 0.0, frame: None },
                    LoftSection { sketch: s2, at: 2.0, frame: None },
                ],
            },
            inputs: vec![],
        };
        let ch = BrepStep {
            key: k2,
            op: BrepOp::Chamfer {
                size: s,
                edges: EdgeSel { any: vec![EdgeFilter { near: Some([10., 0., 0.]), ..Default::default() }], named: vec![] },
            },
            inputs: vec![k1],
        };
        match engine.display_properties(vec![loft, ch], &stop) {
            Ok(p) => writeln!(f, "facade_oblique_loft_s{s}\texact\t{:.12}\t-\t-", p.volume).unwrap(),
            Err(e) => writeln!(f, "facade_oblique_loft_s{s}\tfailed\t-\t-\t{}", e.message.replace('\n', " ")).unwrap(),
        }
    }

    // 3B: Direct facade Loft between rotated rectangles (true ruled BSpline side faces & spline edges!)
    for &s in &[0.5, 1.99999, 2.0, 2.00001, 2.5] {
        let k1 = key(nk); nk += 1;
        let k2 = key(nk); nk += 1;
        let s1 = Sketch::new(vec![Shape::Polygon { points: vec![[-10., -10.], [10., -10.], [10., 10.], [-10., 10.]], fillet: 0. }]);
        let a = 15.0f64.to_radians();
        let rot = |x: f64, y: f64| [x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos()];
        let s2 = Sketch::new(vec![Shape::Polygon { points: vec![rot(-10., -10.), rot(10., -10.), rot(10., 10.), rot(-10., 10.)], fillet: 0. }]);
        let loft = BrepStep {
            key: k1,
            op: BrepOp::Loft {
                plane: GPlane::Xy,
                sections: vec![
                    LoftSection { sketch: s1, at: 0.0, frame: None },
                    LoftSection { sketch: s2, at: 2.0, frame: None },
                ],
            },
            inputs: vec![],
        };
        let ch = BrepStep {
            key: k2,
            op: BrepOp::Chamfer {
                size: s,
                edges: EdgeSel { any: vec![EdgeFilter { near: Some([0., -10., 0.]), ..Default::default() }], named: vec![] },
            },
            inputs: vec![k1],
        };
        match engine.display_properties(vec![loft, ch], &stop) {
            Ok(p) => writeln!(f, "facade_twisted_loft_s{s}\texact\t{:.12}\t-\t-", p.volume).unwrap(),
            Err(e) => writeln!(f, "facade_twisted_loft_s{s}\tfailed\t-\t-\t{}", e.message.replace('\n', " ")).unwrap(),
        }
    }

    // 3C: Direct facade Box cut by tilted cylinder (3D BSpline edge on face beside chamfer!)
    for &s in &[1.0, 1.99999, 2.0, 2.00001, 2.5] {
        let kb = key(nk); nk += 1;
        let kc = key(nk); nk += 1;
        let kp = key(nk); nk += 1;
        let kcut = key(nk); nk += 1;
        let kch = key(nk); nk += 1;
        let steps = vec![
            BrepStep { key: kb, op: BrepOp::Box { size: [30., 20., 10.] }, inputs: vec![] },
            BrepStep { key: kc, op: BrepOp::Cylinder { radius: 6.0, top_radius: 6.0, height: 40. }, inputs: vec![] },
            BrepStep { key: kp, op: BrepOp::Place { at: [15., 0., 5.], rotate: [15., 0., 0.], scale: [1.; 3] }, inputs: vec![kc] },
            BrepStep { key: kcut, op: BrepOp::Boolean { mode: BoolMode::Difference }, inputs: vec![kb, kp] },
            BrepStep {
                key: kch,
                op: BrepOp::Chamfer {
                    size: s,
                    edges: EdgeSel { any: vec![EdgeFilter { near: Some([15., 0., -5.]), ..Default::default() }], named: vec![] },
                },
                inputs: vec![kcut],
            },
        ];
        match engine.display_properties(steps, &stop) {
            Ok(p) => writeln!(f, "facade_tilted_cyl_s{s}\texact\t{:.12}\t-\t-", p.volume).unwrap(),
            Err(e) => writeln!(f, "facade_tilted_cyl_s{s}\tfailed\t-\t-\t{}", e.message.replace('\n', " ")).unwrap(),
        }
    }

    // 4. Stadium-to-smaller-stadium exact Loft with arc sides (Solid::Loft)
    let _ = (Outline::Circle { center: [0.; 2], radius: 1. }, Plane::Xy, Segment::Line { to: [0.; 2] });
}
