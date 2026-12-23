//! Probe for shellcorner2 item 4 (not committed): saved files across the change of corner.
//! SC2_SAVE=<folder>: build on this tree and save each variant as <folder>/<name>.solid.unchecked.
//! SC2_OPEN=<folder>: open each saved variant on this tree and report its rows; then Undo and
//! Redo of the wall 2 -> 2.5 and back, and a round trip through Save.
#[path = "support/last_allowance.rs"]
mod last_allowance;
use last_allowance::LastAllowance;
use solid_engine::{FacePick, Mesh, Outline, Plane, Segment};
use solid_model::{Document, ItemId};
use std::f64::consts::PI;
use std::path::Path;

const VARIANTS: [&str; 8] = ["floor", "wall-x", "wall-y", "fillet", "strip-hole", "strip-radial", "strip-edge", "strip-sketch"];

fn stock_doc() -> (Document, ItemId) {
    let pts = [[0., 0.], [20., 0.], [20., 20.], [40., 20.], [40., 40.], [0., 40.]];
    let mut doc = Document::new();
    let sk = doc.add_sketch(Plane::Xy);
    doc.sketch_add(sk, Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() }).unwrap();
    let ex = doc.extrude(sk, 10.).unwrap();
    let h = doc.hole(ex, 2., None, FacePick { point: [10., 10., 10.], normal: [0., 0., 1.] }).unwrap();
    (doc, h)
}

fn stock_only() -> Document {
    stock_doc().0
}

fn base() -> (Document, ItemId) {
    let (mut doc, h) = stock_doc();
    let shell = doc.shell_faces(h, 2., vec![FacePick { point: [5., 35., 10.], normal: [0., 0., 1.] }]).unwrap();
    (doc, shell)
}

fn attach(doc: &mut Document, body: ItemId, mesh: &Mesh, pick: FacePick) -> Result<ItemId, String> {
    let face = mesh.face_at(pick.point, pick.normal).ok_or("no face at the pick")?;
    let (name, grid, plane) = mesh.sketch_support(face as usize).ok_or("the face is no sketch support")?;
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).map_err(|e| format!("the plane does not resolve: {}", e.message))?;
    let id = doc.add_sketch(plane);
    doc.attach_sketch(id, body, name, grid, plane, (frame.position, frame.rotation))?;
    Ok(id)
}

/// The row's face name, as the app stores it from the face clicked.
fn named_face(doc: &mut Document, id: Option<ItemId>, mesh: &Mesh, at: FacePick, note: &mut String) {
    match (id, mesh.face_at(at.point, at.normal)) {
        (Some(id), Some(face)) => {
            let name = mesh.face_names[face as usize].clone();
            *note += &format!("face name {:?}; ", name.as_ref().map(|n| doc.pick_description(n)));
            doc.set_pick_names(id, vec![name]);
        }
        _ => *note += "no face name; ",
    }
}

fn variant(name: &str, engine: &mut LastAllowance) -> (Document, String) {
    let (mut doc, shell) = base();
    let mesh = engine.build(&doc.tagged_solid_of(shell).unwrap()).unwrap();
    let s2 = (2f64).sqrt();
    let mut note = String::new();
    match name {
        "floor" => {
            let pick = FacePick { point: [10., 30., 2.], normal: [0., 0., 1.] };
            match attach(&mut doc, shell, &mesh, pick) { Ok(id) => note += &format!("sketch {id} on the floor; "), Err(e) => note += &format!("sketch refused: {e}; ") }
            let at = FacePick { point: [30., 30., 2.], normal: [0., 0., 1.] };
            let h = doc.hole(shell, 2., None, at);
            named_face(&mut doc, h, &mesh, at, &mut note);
            note += &format!("hole {h:?} on the floor");
        }
        "wall-x" => match attach(&mut doc, shell, &mesh, FacePick { point: [18., 10., 6.], normal: [-1., 0., 0.] }) {
            Ok(id) => note += &format!("sketch {id} on the moved face x = 18"),
            Err(e) => note += &format!("sketch refused: {e}"),
        },
        "wall-y" => match attach(&mut doc, shell, &mesh, FacePick { point: [30., 22., 6.], normal: [0., 1., 0.] }) {
            Ok(id) => note += &format!("sketch {id} on the moved face y = 22"),
            Err(e) => note += &format!("sketch refused: {e}"),
        },
        "fillet" => {
            let f = doc.fillet(shell, 0.5, vec![[18., 10., 2.]]);
            match (f, mesh.edge_at([18., 10., 2.])) {
                (Some(id), Some(e)) => {
                    let name = mesh.edge_names[e as usize].clone();
                    note += &format!("edge name {:?}; ", name.as_ref().map(|n| doc.pick_description(n)));
                    doc.set_pick_names(id, vec![name]);
                }
                _ => note += "no edge name; ",
            }
            note += &format!("fillet {f:?} on the floor's edge along x = 18");
        }
        "strip-hole" => {
            let at = FacePick { point: [20. - s2, 20. + s2, 6.], normal: [-1. / s2, 1. / s2, 0.] };
            let h = doc.hole(shell, 1., Some(1.), at);
            named_face(&mut doc, h, &mesh, at, &mut note);
            note += &format!("hole {h:?} on the rounded strip, by its point and the face's name");
        }
        "strip-radial" => {
            let at = FacePick { point: [20. - s2, 20. + s2, 6.], normal: [-1. / s2, 1. / s2, 0.] };
            match mesh.face_at(at.point, at.normal) {
                Some(face) => match mesh.cylinder_hole_pick(solid_engine::MeshHit { part: solid_engine::MeshPart::Face(face), point: at.point, normal: at.normal }) {
                    Ok(Some(pick)) => { let h = doc.hole_on_cylinder(shell, pick, 1.); note += &format!("radial hole {h:?} on the rounded strip"); }
                    Ok(None) => note += "radial hole: no cylinder pick on the strip",
                    Err(e) => note += &format!("radial hole refused: {}", e.message),
                },
                None => note += "no face at the strip",
            }
        }
        "strip-edge" => {
            let at = [20. - s2, 20. + s2, 2.];
            let f = doc.fillet(shell, 0.5, vec![at]);
            match (f, mesh.edge_at(at)) {
                (Some(id), Some(e)) => {
                    let name = mesh.edge_names[e as usize].clone();
                    note += &format!("edge name {:?}; ", name.as_ref().map(|n| doc.pick_description(n)));
                    doc.set_pick_names(id, vec![name]);
                }
                _ => note += "no edge name; ",
            }
            note += &format!("fillet {f:?} on the floor's edge along the rounded strip");
        }
        "strip-sketch" => match attach(&mut doc, shell, &mesh, FacePick { point: [20. - s2, 20. + s2, 6.], normal: [-1. / s2, 1. / s2, 0.] }) {
            Ok(id) => note += &format!("sketch {id} on the rounded strip"),
            Err(e) => note += &format!("sketch refused: {e}"),
        },
        _ => unreachable!(),
    }
    (doc, note)
}

fn report(doc: &Document, engine: &mut LastAllowance) -> Vec<String> {
    let mut lines = Vec::new();
    for item in doc.items() {
        let id = item.id;
        let mut line = format!("item {id} {:?}", item.name);
        if let Some(q) = doc.sketch_plane_query(id) {
            match engine.build(&q) {
                Ok(m) => match m.sketch_frame { Some(f) => line += &format!(" sketch at {:?} normal {:?}", f.position.map(|v| (v * 1e6).round() / 1e6), f.axes().2.map(|v| (v * 1e6).round() / 1e6)), None => line += " sketch: no frame" },
                Err(e) => line += &format!(" sketch fails: {}", e.message),
            }
        }
        if item.is_body() {
            match doc.build_history(id, &mut solid_engine::MeshEngine::new(), &|| false) {
                Some(h) => {
                    let row = &h.rows[&id];
                    match (&row.mesh, row.reason(), row.waiting_for) {
                        (_, Some(why), _) => line += &format!(" fails: {why}"),
                        (_, _, Some(w)) => line += &format!(" waits for {w}"),
                        (Some(m), None, None) => line += &format!(" builds {} volume {:.6}", if m.exact { "exact" } else { "approx" }, m.volume),
                        (None, None, None) => line += " no mesh",
                    }
                }
                None => line += " stopped",
            }
        }
        lines.push(line);
    }
    lines
}

fn sharp(t: f64) -> f64 {
    10. * (1200. - PI) - (10. - t) * (1200. - 160. * t + 4. * t * t - PI * (1. + t) * (1. + t))
}

fn rolled(t: f64) -> f64 {
    sharp(t) - (10. - t) * t * t * (1. - PI / 4.)
}

#[test]
fn saved_files() {
    let mut engine = LastAllowance::new();
    if let Some(folder) = std::env::var_os("SC2_SAVE") {
        // the stock alone, for the windows of item 8: the L with its far Hole, no Shell
        let stock = stock_only();
        std::fs::write(Path::new(&folder).join("L-far-hole.solid.unchecked"), stock.to_json()).unwrap();
        eprintln!("== stock: {:?}", stock.items().iter().map(|i| i.name.clone()).collect::<Vec<_>>());
        for name in VARIANTS {
            let (doc, note) = variant(name, &mut engine);
            std::fs::write(Path::new(&folder).join(format!("L-far-hole-shell2-{name}.solid.unchecked")), doc.to_json()).unwrap();
            eprintln!("== {name}: {note}");
            for l in report(&doc, &mut engine) {
                eprintln!("   {l}");
            }
        }
    }
    if let Some(folder) = std::env::var_os("SC2_OPEN") {
        for name in VARIANTS {
            let path = Path::new(&folder).join(format!("L-far-hole-shell2-{name}.solid.unchecked"));
            let text = std::fs::read_to_string(&path).unwrap();
            let doc = Document::from_json(&text).unwrap();
            eprintln!("== opened {name}");
            for l in report(&doc, &mut engine) {
                eprintln!("   {l}");
            }
        }
        // Undo and Redo of the wall across the change of corner, then Save and open again.
        let path = Path::new(&folder).join("L-far-hole-shell2-floor.solid.unchecked");
        let text = std::fs::read_to_string(&path).unwrap();
        let mut doc = Document::from_json(&text).unwrap();
        let shell = doc.items().iter().find(|i| i.name.starts_with("Shell")).unwrap().id;
        let measure = |doc: &Document, engine: &mut LastAllowance, at: &str| {
            let m = engine.build(&doc.tagged_solid_of(shell).unwrap()).unwrap();
            let t = if at.contains("2.5") { 2.5 } else { 2. };
            eprintln!("   {at}: shell exact {} volume {:.6}; sharp {:.6}, rolled {:.6}", m.exact, m.volume, sharp(t), rolled(t));
        };
        eprintln!("== undo and redo");
        measure(&doc, &mut engine, "opened, wall 2");
        assert!(doc.set_shell(shell, 2.5));
        measure(&doc, &mut engine, "edited, wall 2.5");
        assert!(doc.undo());
        measure(&doc, &mut engine, "undone, wall 2");
        assert!(doc.redo());
        measure(&doc, &mut engine, "redone, wall 2.5");
        assert!(doc.undo());
        measure(&doc, &mut engine, "undone again, wall 2");
        for l in report(&doc, &mut engine) {
            eprintln!("   {l}");
        }
        let saved = doc.to_json();
        eprintln!("== save: the text {} the file opened", if saved == text { "is the same as" } else { "differs from" });
        let back = Document::from_json(&saved).unwrap();
        measure(&back, &mut engine, "saved and opened, wall 2");
        for l in report(&back, &mut engine) {
            eprintln!("   {l}");
        }
    }
}
