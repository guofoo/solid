use solid_engine::{MeshEngine, Outline, Plane, Profile, Segment, Solid};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

fn check_doc(name: &str, doc: &Document, body: u64, pick: [f64; 3], fillet_r: f64, chamfer_s: f64) {
    let stock_s = doc.tagged_solid_of(body).unwrap();
    let stock_m = MeshEngine::new().build_within(&stock_s, FINAL).unwrap();
    let pe = stock_m.edge_at(pick);
    let prun = pe.map(|e| stock_m.tangent_run(&[e as usize])).unwrap_or_default();
    let prun_len: f64 = prun.iter().map(|&e| stock_m.edge_info[e].length).sum();
    let pick_len = pe.map(|e| stock_m.edge_info[e as usize].length).unwrap_or(-1.);
    println!(
        "1d4 | {name:26} | stock_exact={} | pick_len={pick_len:.3} pre_run=({} edges, {prun_len:.3} mm)",
        stock_m.exact, prun.len()
    );
    for (tool, size, round) in [("Fillet", fillet_r, true), ("Chamfer", chamfer_s, false)] {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let fid = if round { d.fillet(body, size, vec![pick]).unwrap() } else { d.chamfer(body, size, vec![pick]).unwrap() };
        let s = d.tagged_solid_of(fid).unwrap();
        match MeshEngine::new().build_within(&s, FINAL) {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                let own_run = m.finish_runs.iter().find(|r| r.owner == fid);
                println!(
                    "      {tool:7}({size}) | exact={} | own_run={own_run:?} | V={:.3} (±{:.3}) | reason={:?}",
                    m.exact, sv.value, sv.error, m.approximation_reason()
                );
            }
            Err(e) => println!("      {tool:7}({size}) | ERR | {:?}", e.message),
        }
    }
}

#[test]
fn probe_1d4_tagged_more() {
    // A. Box 40x20x40 + Fillet R8 on front-right vertical + Box cut tilted 15 deg + Fillet R8 on front-left?
    // Wait: let's test tilted_top with Fillet 2 and Chamfer 1, AND tilted_top with a 25 deg tilt!
    for tilt in [15.0f64, 25.0, 35.0] {
        let mut doc = Document::new();
        let b1 = doc.add(ShapeKind::Box);
        doc.set_shape(b1, Shape::Box { width: 40., height: 20., depth: 40. });
        doc.set_position(b1, [0., 0., 0.]);
        let f1 = doc.fillet(b1, 8.0, vec![[20., 0., 20.]]).unwrap();
        let b2 = doc.add(ShapeKind::Box);
        doc.set_shape(b2, Shape::Box { width: 100., height: 20., depth: 100. });
        doc.set_position(b2, [0., 16., 0.]);
        doc.set_rotation(b2, [tilt, 0., 0.]);
        let cut = doc.combine(CombineMode::Cut, &[f1, b2]).unwrap();
        let r = tilt.to_radians();
        let y_front = 16. - 10. / r.cos() - 20. * r.tan();
        check_doc(&format!("tilted_{tilt}deg_vR8"), &doc, cut, [0., y_front, 20.], 2.0, 1.0);
    }

    // B. Box 40x20x40 + vertical Fillet R8 + curved cylinder cut on top (radius 25, along X)
    let mut doc = Document::new();
    let b1 = doc.add(ShapeKind::Box);
    doc.set_shape(b1, Shape::Box { width: 40., height: 20., depth: 40. });
    doc.set_position(b1, [0., 0., 0.]);
    let f1 = doc.fillet(b1, 8.0, vec![[20., 0., 20.]]).unwrap();
    let c1 = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c1, Shape::Cylinder { radius: 40., height: 100. });
    doc.set_position(c1, [0., 44., 0.]);
    doc.set_rotation(c1, [0., 0., 90.]);
    let cut = doc.combine(CombineMode::Cut, &[f1, c1]).unwrap();
    let y_front = 44. - (1600f64 - 400.).sqrt();
    check_doc("box_vR8_cyl_top", &doc, cut, [0., y_front, 20.], 2.0, 1.0);

    // C. Box 40x20x40 + vertical Fillet R8 + Cone/Cylinder cut on top tilted 10 deg
    let mut doc = Document::new();
    let b1 = doc.add(ShapeKind::Box);
    doc.set_shape(b1, Shape::Box { width: 40., height: 20., depth: 40. });
    doc.set_position(b1, [0., 0., 0.]);
    let f1 = doc.fillet(b1, 8.0, vec![[20., 0., 20.]]).unwrap();
    let c1 = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c1, Shape::Cylinder { radius: 40., height: 100. });
    doc.set_position(c1, [0., 45., 0.]);
    doc.set_rotation(c1, [0., 15., 90.]);
    let cut = doc.combine(CombineMode::Cut, &[f1, c1]).unwrap();
    // Find front-top edge on mesh
    let sm = MeshEngine::new().build_within(&doc.tagged_solid_of(cut).unwrap(), FINAL).unwrap();
    let best = sm.edge_info.iter().filter(|e| (e.middle[2] - 20.).abs() < 0.2 && e.middle[1] > 0. && e.length > 5.).next();
    if let Some(e) = best {
        check_doc("box_vR8_skew_cyl_top", &doc, cut, e.middle, 2.0, 1.0);
    }

    // D. Plate with flared 0.4 mm edge + R5 tangent arc (via Solid::Tagged directly to check own_run)
    let flared_r5 = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-0.2, 0.],
                segments: vec![
                    Segment::Line { to: [0.2, 0.] },
                    Segment::Arc {
                        through: [0.2 + 5. * (0.5f64).sqrt(), 5. - 5. * (0.5f64).sqrt()],
                        to: [5.2, 5.],
                    },
                    Segment::Line { to: [5.2, 20.] },
                    Segment::Line { to: [-10.2, 20.] },
                    Segment::Line { to: [-10.2, 10.] },
                    Segment::Line { to: [-0.2, 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    for (tool, size, round) in [("Fillet", 2.0, true), ("Chamfer", 1.0, false)] {
        let mut tag = solid_engine::NodeTag::new(99, tool);
        tag.set_edge_hits([[0., 0., 10.]].into_iter());
        let finish = if round {
            Solid::Fillet { solid: flared_r5.clone().into(), radius: size, edges: vec![[0., 0., 10.]] }
        } else {
            Solid::Chamfer { solid: flared_r5.clone().into(), size, edges: vec![[0., 0., 10.]] }
        }.tagged(tag);
        match MeshEngine::new().build_within(&finish, FINAL) {
            Ok(m) => {
                let own_run = m.finish_runs.iter().find(|r| r.owner == 99);
                println!("1d4 | flared0.4_arcR5 {tool:7}({size}) | exact={} | own_run={own_run:?} | reason={:?}", m.exact, m.approximation_reason());
            }
            Err(e) => println!("1d4 | flared0.4_arcR5 {tool:7}({size}) | ERR | {:?}", e.message),
        }
    }

    // E. 2-degree shallow corner + tangent R5 arc! Exact kernel chains 2 deg as tangent (<= 3 deg), triangles?
    // Or: 2-degree bend between two 20 mm straight edges on a thin flared wedge!
    let deg2 = 2f64.to_radians();
    let bend2 = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-20., 0.],
                segments: vec![
                    Segment::Line { to: [0., 0.] },
                    Segment::Line { to: [20. * deg2.cos(), 20. * deg2.sin()] },
                    Segment::Line { to: [20. * deg2.cos(), 20.] },
                    Segment::Line { to: [-20., 20.] },
                    Segment::Line { to: [-20., 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    for (tool, size, round) in [("Fillet", 2.0, true), ("Chamfer", 1.0, false)] {
        let mut tag = solid_engine::NodeTag::new(99, tool);
        tag.set_edge_hits([[-10., 0., 10.]].into_iter());
        let finish = if round {
            Solid::Fillet { solid: bend2.clone().into(), radius: size, edges: vec![[-10., 0., 10.]] }
        } else {
            Solid::Chamfer { solid: bend2.clone().into(), size, edges: vec![[-10., 0., 10.]] }
        }.tagged(tag);
        let sm = MeshEngine::new().build_within(&bend2, FINAL).unwrap();
        let pe = sm.edge_at([-10., 0., 10.]).unwrap();
        let prun = sm.tangent_run(&[pe as usize]);
        match MeshEngine::new().build_within(&finish, FINAL) {
            Ok(m) => {
                let own_run = m.finish_runs.iter().find(|r| r.owner == 99);
                println!("1d4 | bend2deg (pre={} edges) {tool:7}({size}) | exact={} | own_run={own_run:?} | reason={:?}", prun.len(), m.exact, m.approximation_reason());
            }
            Err(e) => println!("1d4 | bend2deg (pre={} edges) {tool:7}({size}) | ERR | {:?}", prun.len(), e.message),
        }
    }
}
