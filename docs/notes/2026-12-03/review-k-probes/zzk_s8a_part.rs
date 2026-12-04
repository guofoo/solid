//! Review K, sketch8a: a sketch on the part whose projection moves in the same step as a typed dimension.
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
const SHEAVE: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid");
#[test]
fn zzk_s8a_part_and_solver_in_one_step() {
    let base = Document::from_json(SHEAVE).unwrap();
    let g = base.sketch_geometry(3).unwrap();
    for (id, c) in &g.constraints { println!("PART dim {id}: {:?} {:?}", c.dimension_value(), base.sketch_constraint_name(3, *id)); }
    let mut said = 0; let mut quiet = 0; let mut refused = 0;
    for rim in [80., 90., 100.] {
        for (id, c) in &g.constraints {
            let Some(v) = c.dimension_value() else { continue };
            for f in [0.9, 0.95, 1.05, 1.1] {
                let mut doc = Document::from_json(SHEAVE).unwrap();
                if rim != 80. { doc.sketch_set_dimension(1, 24, rim).unwrap(); }
                let mut engine = MeshEngine::new();
                let drawing = engine.build(&doc.sketch_plane_query(3).unwrap()).unwrap();
                let (r, edit) = doc.file_snapshot().edit_sketch(3, |d| d.edit_on_part(3, drawing.sketch_geometry.as_deref(), |d| d.sketch_set_dimension(3, *id, v * f)));
                match (r, edit) {
                    (Ok(()), Some(e)) => {
                        assert!(doc.commit_sketch_edit(e));
                        let n = doc.sketch_motion_notices().to_vec();
                        let miss = doc.sketch_geometry(3).unwrap().miss();
                        doc.undo(); let u = doc.sketch_motion_notices().to_vec();
                        doc.redo(); let rd = doc.sketch_motion_notices().to_vec();
                        if n.is_empty() { quiet += 1 } else { said += 1; println!("PART rim {rim} dim {id} x{f}: {n:?} | undo {u:?} | redo {rd:?} miss {miss:.2e}"); }
                        if n.iter().any(|t| t.contains("Line 4")) || miss > 1e-6 { println!("PART !!! rim {rim} dim {id} x{f}: {n:?} miss {miss:.2e}"); }
                    }
                    (Err(x), _) => { refused += 1; println!("PART refused rim {rim} dim {id} x{f}: {x}"); }
                    (Ok(()), None) => println!("PART no change rim {rim} dim {id} x{f}"),
                }
            }
        }
    }
    println!("PART TOTAL said {said} quiet {quiet} refused {refused}");
}

fn point(doc: &Document, s: u64, p: u32) -> [f64; 2] { doc.sketch_geometry(s).unwrap().points.iter().find(|r| r.0 == p).unwrap().1 }

#[test]
fn zzk_s8a_which_sketch1_dim_shifts_the_side() {
    let base = Document::from_json(SHEAVE).unwrap();
    for (id, c) in base.sketch_geometry(1).unwrap().constraints {
        let Some(v) = c.dimension_value() else { continue };
        let mut doc = Document::from_json(SHEAVE).unwrap();
        if doc.sketch_set_dimension(1, id, v * 1.1).is_err() { continue }
        let mut engine = MeshEngine::new();
        let drawing = engine.build(&doc.sketch_plane_query(3).unwrap()).unwrap();
        let g = drawing.sketch_geometry.as_ref().unwrap();
        let p4 = g.points.iter().find(|r| r.0 == 4).unwrap().1;
        println!("SIDE sketch1 dim {id} {:?} x1.1 -> point 4 at {p4:?}, point 3 at {:?}", base.sketch_constraint_name(1, id), g.points.iter().find(|r| r.0 == 3).unwrap().1);
    }
}

#[test]
fn zzk_s8a_drawn_centreline_and_part_move_together() {
    // Add a drawn vertical centreline in Sketch 3, 5 mm from point 1, by editing the file.
    let cut = SHEAVE.find("\"part_curves\":[[4,4,2]]").unwrap();
    let (head, tail) = SHEAVE.split_at(cut);
    let end = tail.find("\"outlines\"").unwrap();
    let (mid, rest) = tail.split_at(end);
    let mid = mid.replace("{\"id\": 7, \"at\": [1.0, 0.0]}", "{\"id\": 7, \"at\": [1.0, 0.0]}, {\"id\": 8, \"at\": [9.0, 10.0]}, {\"id\": 9, \"at\": [9.0, 20.0]}")
        .replace("\"construction\": true, \"guide\": true}]", "\"construction\": true, \"guide\": true}, {\"id\": 6, \"number\": 6, \"type\": \"line\", \"a\": 8, \"b\": 9, \"construction\": true}]")
        .replace("\"next_ids\": [8, 6, 9]", "\"next_ids\": [10, 7, 11]")
        .replace("{\"id\": 8, \"type\": \"equal\", \"a\": 3, \"b\": 2}]", "{\"id\": 8, \"type\": \"equal\", \"a\": 3, \"b\": 2}, {\"id\": 9, \"type\": \"vertical\", \"curve\": 6}, {\"id\": 10, \"number\": 4, \"type\": \"distance_to_line\", \"point\": 1, \"curve\": 6, \"value\": 5.0}]");
    let text = format!("{head}{mid}{rest}");
    let side = std::env::var("ZZK_SIDE").ok().and_then(|s| s.parse::<u32>().ok());
    for (label, part_dim) in [("rim only", None), ("side moves", side)] {
        for value in [6.0, 5.0 + 0.0000004, 5.0] {
            let mut doc = match Document::from_json(&text) { Ok(d) => d, Err(e) => { println!("CL file refused: {e}"); return } };
            println!("CL names: {:?} {:?} state {:?}", doc.sketch_constraint_name(3, 10), doc.sketch_constraint_name(3, 9), doc.sketch_state(3).map(|s| (s.state, s.freedom)));
            doc.sketch_set_dimension(1, 24, 100.).unwrap();
            if let Some(k) = part_dim { let v = doc.sketch_geometry(1).unwrap().constraints.iter().find(|r| r.0 == k).unwrap().1.dimension_value().unwrap(); doc.sketch_set_dimension(1, k, v * 1.1).unwrap(); }
            let before8 = point(&doc, 3, 8); let before1 = point(&doc, 3, 1);
            let mut engine = MeshEngine::new();
            let drawing = engine.build(&doc.sketch_plane_query(3).unwrap()).unwrap();
            let supplied = drawing.sketch_geometry.as_ref().unwrap();
            let s8 = supplied.points.iter().find(|r| r.0 == 8).unwrap().1; let s4 = supplied.points.iter().find(|r| r.0 == 4).unwrap().1;
            let (r, edit) = doc.file_snapshot().edit_sketch(3, |d| d.edit_on_part(3, Some(supplied), |d| d.sketch_set_dimension(3, 10, value)));
            if let Err(e) = r { println!("CL {label} {value}: refused {e}"); continue }
            let Some(e) = edit else { println!("CL {label} {value}: no change"); continue };
            assert!(doc.commit_sketch_edit(e));
            let a8 = point(&doc, 3, 8); let a1 = point(&doc, 3, 1);
            println!("CL {label} D={value}: point 8 file {before8:?} supplied {s8:?} after {a8:?} (solver share {:.9}, total {:.9}); point 1 {before1:?}->{a1:?}; projection point 4 supplied {s4:?}; miss {:.2e}",
                a8[0] - s8[0], a8[0] - before8[0], doc.sketch_geometry(3).unwrap().miss());
            println!("CL   notices {:?}", doc.sketch_motion_notices());
            doc.undo(); println!("CL   undo {:?}", doc.sketch_motion_notices());
            doc.redo(); println!("CL   redo {:?}", doc.sketch_motion_notices());
            doc.undo(); println!("CL   undo {:?}", doc.sketch_motion_notices());
        }
    }
}
