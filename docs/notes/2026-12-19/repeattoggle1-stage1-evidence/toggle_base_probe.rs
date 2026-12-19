//! Measurement 1 (`toggle_base.tsv`): reproduces the exact 68 rows of `table_toggles.tsv`
//! across `main`, `e787d107`, and `HEAD` (`eed457b2`) to identify any `repeatin1` regression.
use solid_engine::{FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, P3};
use solid_model::{Axis, CombineMode, Document, ExtrusionEnd, ItemId, PatternKind};
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn build_exact(engine: &mut MeshEngine, doc: &Document, root: ItemId) -> Arc<Mesh> {
    let hb = doc.build_history(root, engine, &|| false).expect("history");
    for (id, row) in &hb.rows {
        assert!(row.failure.is_none(), "row {id} failed: {:?}", row.reason());
    }
    hb.rows[&root].mesh.clone().expect("mesh")
}

fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [pt[0] - fr.position[0], pt[1] - fr.position[1], pt[2] - fr.position[2]];
    [
        d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
        d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
    ]
}

fn boss_doc(engine: &mut MeshEngine) -> (Document, ItemId) {
    let mut doc = Document::new();
    let s1 = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    doc.try_sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
    let plate = doc.extrude(s1, 10.).unwrap();
    let m = build_exact(engine, &doc, plate);
    let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(top).unwrap();
    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let s2 = doc.add_sketch(plane);
    doc.attach_sketch(s2, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
    doc.try_sketch_add(s2, Outline::Rect { center: to_local(fr, [-20., -15., 10.]), size: [10., 10.] }).unwrap();
    let (u, _) = doc.extrude_on_body(CombineMode::Union, plate, s2, 10.).unwrap();
    (doc, u)
}

fn add_later(engine: &mut MeshEngine, doc: &mut Document, body: ItemId, tk: &str, later: &str) -> ItemId {
    let m0 = build_exact(engine, doc, body);
    let (fp, ep, size) = match tk {
        "RepeatedOnly" => ([-20., -15., 20.], [-15., -15., 20.], 0.5),
        "RestOfBody" => ([35., 35., 10.], [50., 0., 10.], 0.5),
        "BetweenTwo" => ([35., 35., 10.], [-15., -15., 10.], 0.5),
        _ => unreachable!(),
    };
    match later {
        "Chamfer" => {
            let e = m0.edge_at(ep).unwrap() as usize;
            let n = m0.edge_name_at(e, ep).unwrap();
            let id = doc.chamfer(body, size, vec![ep]).unwrap();
            doc.set_pick_names(id, vec![Some(n)]);
            id
        }
        "Fillet" => {
            let e = m0.edge_at(ep).unwrap() as usize;
            let n = m0.edge_name_at(e, ep).unwrap();
            let id = doc.fillet(body, size, vec![ep]).unwrap();
            doc.set_pick_names(id, vec![Some(n)]);
            id
        }
        "HoleFace" => {
            let at = FacePick { point: fp, normal: [0., 0., 1.] };
            let f = m0.face_at(at.point, at.normal).unwrap() as usize;
            let n = m0.face_name(f).unwrap().clone();
            let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let id = doc.hole(body, 3., Some(4.), at).unwrap();
            doc.set_pick_names(id, vec![Some(n)]);
            id
        }
        "SketchFaceExtrude" => {
            let f = m0.face_at(fp, [0., 0., 1.]).unwrap() as usize;
            let (n, grid, plane) = m0.sketch_support(f).unwrap();
            let fr = m0.resolve_sketch_plane(&n, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, body, n, grid, plane, (fr.position, fr.rotation)).unwrap();
            doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).unwrap();
            doc.extrude_on_body(CombineMode::Union, body, sk, 3.).unwrap().0
        }
        "UpToFace" => {
            let f = m0.face_at(fp, [0., 0., 1.]).unwrap() as usize;
            let n = m0.face_name(f).unwrap().clone();
            let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
            doc.try_sketch_add(sk, Outline::Circle { center: [fp[0], fp[1]], radius: 1.5 }).unwrap();
            let (cut, _) = doc.extrude_on_body(CombineMode::Cut, body, sk, 5.).unwrap();
            doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).unwrap();
            cut
        }
        _ => unreachable!(),
    }
}

fn eval_status(engine: &mut MeshEngine, doc: &Document, root: ItemId) -> (bool, f64, String) {
    let hb = doc.build_history(root, engine, &|| false).expect("history");
    let mut errs: Vec<(u64, String)> = hb
        .rows
        .iter()
        .filter_map(|(&id, r)| r.reason().map(|s| (id, s.replace(['\t', '\n'], " "))))
        .collect();
    errs.sort_by_key(|(id, _)| *id);
    let ok = errs.is_empty();
    let vol = hb.rows.get(&root).and_then(|r| r.mesh.as_ref()).map_or(f64::NAN, |m| m.volume);
    let msg = errs.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join(" || ");
    let _ = CPU;
    (ok, vol, msg)
}

#[test]
fn measure_toggle_base_68() {
    let out_path = std::env::var("TOGGLE_BASE_OUT").expect("TOGGLE_BASE_OUT");
    let mut engine = MeshEngine::new();
    let mut lines = vec![
        "toggle\tstock\ttarget_kind\tlater_row\trepeat\tbefore_ok\tbefore_vol\tbefore_err\tafter_ok\tafter_vol\tafter_err".to_string(),
    ];

    for (toggle_name, init_whole, new_whole) in [("whole_off_to_on", false, true), ("whole_on_to_off", true, false)] {
        for (tk, laters) in [
            ("RepeatedOnly", &["Chamfer", "Fillet", "HoleFace", "SketchFaceExtrude", "UpToFace"][..]),
            ("RestOfBody", &["Chamfer", "Fillet", "HoleFace", "SketchFaceExtrude", "UpToFace"][..]),
            ("BetweenTwo", &["Chamfer", "Fillet"][..]),
        ] {
            for &later in laters {
                for rep in ["Linear1D", "Mirror"] {
                    let (mut doc, boss) = boss_doc(&mut engine);
                    let root = add_later(&mut engine, &mut doc, boss, tk, later);
                    let wrapper = doc
                        .wrap_body(boss, |d| match rep {
                            "Linear1D" => {
                                let p = d.pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 120., count: 2 })?;
                                d.set_whole_body(p, init_whole);
                                Some(p)
                            }
                            "Mirror" => d.mirror_with_mode(boss, Plane3::Yz, 60., true, init_whole),
                            _ => unreachable!(),
                        })
                        .unwrap();
                    let (b_ok, b_vol, b_err) = eval_status(&mut engine, &doc, root);
                    assert!(doc.set_whole_body(wrapper, new_whole));
                    let (a_ok, a_vol, a_err) = eval_status(&mut engine, &doc, root);
                    lines.push(format!(
                        "{toggle_name}\tBoss\t{tk}\t{later}\t{rep}\t{b_ok}\t{b_vol:.3}\t{b_err}\t{a_ok}\t{a_vol:.3}\t{a_err}"
                    ));
                }
            }
        }
    }

    for (toggle_name, init_keep, new_keep) in [("keep_on_to_off", true, false), ("keep_off_to_on", false, true)] {
        for whole_body in [false, true] {
            let stock_label = if whole_body { "Boss(whole=true)" } else { "Boss(whole=false)" };
            let cases: &[(&str, &[&str])] = if whole_body {
                &[("RepeatedOnly", &["Chamfer", "HoleFace", "SketchFaceExtrude"])]
            } else {
                &[
                    ("RepeatedOnly", &["Chamfer", "HoleFace", "SketchFaceExtrude"]),
                    ("RestOfBody", &["Chamfer", "HoleFace", "SketchFaceExtrude"]),
                    ("BetweenTwo", &["Chamfer"]),
                ]
            };
            for &(tk, laters) in cases {
                for &later in laters {
                    let (mut doc, boss) = boss_doc(&mut engine);
                    let root = add_later(&mut engine, &mut doc, boss, tk, later);
                    let off = if whole_body { 60. } else { 0. };
                    let plane = if whole_body { Plane3::Yz } else { Plane3::Xz };
                    let wrapper = doc
                        .wrap_body(boss, |d| d.mirror_with_mode(boss, plane, off, init_keep, whole_body))
                        .unwrap();
                    let (b_ok, b_vol, b_err) = eval_status(&mut engine, &doc, root);
                    assert!(doc.set_mirror(wrapper, plane, off, new_keep));
                    let (a_ok, a_vol, a_err) = eval_status(&mut engine, &doc, root);
                    lines.push(format!(
                        "{toggle_name}\t{stock_label}\t{tk}\t{later}\tMirror\t{b_ok}\t{b_vol:.3}\t{b_err}\t{a_ok}\t{a_vol:.3}\t{a_err}"
                    ));
                }
            }
        }
    }

    assert_eq!(lines.len(), 69, "expected 68 rows + header");
    std::fs::write(&out_path, lines.join("\n") + "\n").unwrap();
    eprintln!("wrote {} rows to {out_path}", lines.len() - 1);
}
