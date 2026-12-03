//! Review J: a dimension to a round edge (inside, on, at the centre; radius changed), and sketches
//! on a base plane that refer to parts (two parts, one deleted; the sketch's own extrude).
use solid_engine::{Constraint, Engine, FacePick, Mesh, MeshEngine, Plane, ProjectedCurve, ProjectedEdge, RoundDistanceFrom, RoundMeasure, P2};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::collections::HashSet;
use std::sync::Arc;

fn query(doc: &Document, sketch: ItemId, engine: &mut MeshEngine) -> Arc<Mesh> {
    engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap()
}
fn attach(doc: &mut Document, body: ItemId, mesh: &Mesh, pick: FacePick) -> ItemId {
    let face = mesh.face_at(pick.point, pick.normal).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let id = doc.add_sketch(plane);
    doc.attach_sketch(id, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    id
}
fn xy(mesh: &Mesh, point: u32) -> Result<P2, String> {
    if let Some(e) = &mesh.sketch_error { return Err(e.message.clone()); }
    Ok(mesh.sketch_geometry.as_ref().unwrap().points.iter().find(|row| row.0 == point).unwrap().1)
}
fn rim_of(mesh: &Mesh, r: f64) -> Option<ProjectedEdge> {
    mesh.sketch_edges.iter().find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Circle { radius, .. }) if (radius - r).abs() < 1e-6)).cloned()
}

#[test]
fn review_j_round_dimension() {
    let out = std::env::var("REVIEWJ_OUT_DIR").ok();
    for (label, at, measure) in [
        ("inside nearest", [3., 0.], RoundMeasure::Nearest), ("inside farthest", [3., 0.], RoundMeasure::Farthest),
        ("on the rim nearest", [10., 0.], RoundMeasure::Nearest), ("on the rim farthest", [10., 0.], RoundMeasure::Farthest),
        ("at the centre nearest", [0., 0.], RoundMeasure::Nearest), ("at the centre farthest", [0., 0.], RoundMeasure::Farthest),
        ("outside nearest", [14., 0.], RoundMeasure::Nearest)] {
        let mut doc = Document::new();
        let plate = doc.add(ShapeKind::Box);
        doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 60. });
        doc.set_position(plate, [0., 0., 0.]);
        let tool = doc.add(ShapeKind::Cylinder);
        doc.set_shape(tool, Shape::Cylinder { radius: 10., height: 40. });
        doc.set_position(tool, [0., 0., 0.]);
        let cut = doc.combine(CombineMode::Cut, &[plate, tool]).unwrap();
        let mut e = MeshEngine::new();
        let mesh = e.build(&doc.tagged_solid_of(cut).unwrap()).unwrap();
        let sk = attach(&mut doc, cut, &mesh, FacePick { point: [20., 5., 20.], normal: [0., 1., 0.] });
        let q = query(&doc, sk, &mut e);
        let Some(rim) = rim_of(&q, 10.) else { println!("ROUND {label}: no rim"); continue };
        let centre = rim.curve.unwrap().center().unwrap();
        // Sketch coordinates of the world point (at[0], 5, at[1]) relative to the rim centre.
        let p = doc.sketch_add_point(sk, [centre[0] + at[0], centre[1] + at[1]], &[]).unwrap();
        let res = doc.edit_on_part(sk, None, |d| {
            let rim_id = d.convert_edges(sk, std::slice::from_ref(&rim), true)?[0];
            let c = d.sketch_geometry(sk).unwrap().dimension_to_round(RoundDistanceFrom::Point(p), rim_id, measure)
                .ok_or("no analytic distance".to_string())?;
            d.sketch_constrain_dimension(sk, c, None)
        });
        let Ok(gap) = res else { println!("ROUND {label}: refused {:?}", res.err()); continue };
        let value = doc.sketch_geometry(sk).unwrap().constraints.iter().find(|r| r.0 == gap).and_then(|r| r.1.dimension_value());
        println!("ROUND {label}: dimension {:?} label {:?}", value, doc.sketch_constraint_name(sk, gap));
        // Fix the point's other freedom with a horizontal relation to the centre: use a Distance along y.
        // Change the hole radius: 10 -> 4 (the point at 3 is then near the rim) and -> 2 (the point is outside the circle).
        for r in [4., 2.] {
            doc.set_shape(tool, Shape::Cylinder { radius: r, height: 40. });
            let q = query(&doc, sk, &mut e);
            let at = xy(&q, p).map(|v| [v[0] - centre[0], v[1] - centre[1]]);
            let d = at.as_ref().map(|v| v[0].hypot(v[1])).ok();
            println!("ROUND {label}: hole radius {r}: point {:?} distance from centre {:?} (value {:?})", at, d, value);
        }
        if let (Some(dir), true) = (&out, label == "inside nearest") {
            doc.save(std::path::Path::new(&format!("{dir}/v39.solid"))).unwrap();
        }
    }
}

fn box_at(doc: &mut Document, width: f64, x: f64) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width, height: 10., depth: 10. });
    doc.set_position(id, [x, 0., 0.]);
    id
}
fn line(mesh: &Mesh, axis: usize, coordinate: f64, allow: impl Fn(&ProjectedEdge) -> bool) -> Option<ProjectedEdge> {
    mesh.sketch_edges.iter().find(|e| allow(e) && matches!(e.curve, Some(ProjectedCurve::Line { a, b })
        if (a[axis] - coordinate).abs() < 1e-6 && (b[axis] - coordinate).abs() < 1e-6)).cloned()
}
fn dimension_to(doc: &mut Document, sketch: ItemId, point: u32, edge: &ProjectedEdge, gap: f64) -> Result<u32, String> {
    doc.edit_on_part(sketch, None, |d| {
        let curve = d.convert_edges(sketch, std::slice::from_ref(edge), true)?[0];
        d.sketch_constrain(sketch, Constraint::DistanceToLine(point, curve, gap))
    })
}

#[test]
fn review_j_plane_references() {
    let out = std::env::var("REVIEWJ_OUT_DIR").ok();
    let mut doc = Document::new();
    let a = box_at(&mut doc, 20., -20.);
    let b = box_at(&mut doc, 20., 20.);
    let s = doc.add_sketch(Plane::Xy);
    let p = doc.sketch_add_point(s, [-8., 7.], &[]).unwrap();
    let q = doc.sketch_add_point(s, [8., 7.], &[]).unwrap();
    let mut e = MeshEngine::new();
    let edges = query(&doc, s, &mut e);
    let right = line(&edges, 0, -10., |x| x.source == Some(a) && x.unique).unwrap();
    let left = line(&edges, 0, 10., |x| x.source == Some(b) && x.unique).unwrap();
    dimension_to(&mut doc, s, p, &right, 2.).unwrap();
    dimension_to(&mut doc, s, q, &left, 2.).unwrap();
    let saved = doc.to_json();
    println!("REFS two parts: version {:?} reopen same bytes {}", saved.split("\"version\":").nth(1).map(|x| x.chars().take(4).collect::<String>()), Document::from_json(&saved).unwrap().to_json() == saved);
    if let Some(dir) = &out { std::fs::write(format!("{dir}/v41.solid"), &saved).unwrap(); }
    // Delete part a.
    let before = doc.sketch_geometry(s).unwrap();
    let del = doc.delete_features(&[a]);
    println!("REFS delete part a: {:?}", del.as_ref().map(|_| "ok").map_err(|x| x.to_string()));
    match doc.sketch_plane_query(s).map(|qq| e.build(&qq)) {
        Some(Ok(m)) => println!("REFS after delete: sketch_error {:?} point p {:?} geometry unchanged {}", m.sketch_error.as_ref().map(|x| x.message.clone()), xy(&m, p), doc.sketch_geometry(s) == Some(before.clone())),
        other => println!("REFS after delete: {:?}", other.map(|r| r.map(|m| m.volume).map_err(|x| x.message))),
    }
    let saved = doc.to_json();
    match Document::from_json(&saved) {
        Ok(d) => println!("REFS after delete: save/reopen same bytes {}", d.to_json() == saved),
        Err(err) => println!("REFS after delete: reopen REFUSED {err}"),
    }
    println!("REFS undo delete {}", doc.undo());

    // The sketch's own extrude: can it refer to it?
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, solid_engine::Outline::Rect { center: [0., 0.], size: [20., 10.] }).unwrap();
    let ex = doc.extrude(s, 5.).unwrap();
    let bodies = doc.projection_bodies(s, &HashSet::new());
    println!("REFS own extrude {ex}: projection bodies {:?}", bodies);
    // Force it: project the extrude's own edges into its sketch.
    match doc.sketch_projection_query(s, &[ex], &HashSet::new(), &HashSet::new()).map(|qq| e.build(&qq)) {
        Some(Ok(m)) => {
            println!("REFS forced own projection: {} edges, error {:?}", m.sketch_edges.len(), m.sketch_error.as_ref().map(|x| x.message.clone()));
            if let Some(edge) = m.sketch_edges.iter().find(|x| x.unique).cloned() {
                let pt = doc.sketch_add_point(s, [30., 0.], &[]).unwrap();
                let r = dimension_to(&mut doc, s, pt, &edge, 3.);
                println!("REFS dimension to own extrude's edge: {r:?}");
                if r.is_ok() {
                    let build = e.build(&doc.tagged_solid_of(ex).unwrap());
                    println!("REFS build after the cycle: {:?}", build.map(|m| m.volume).map_err(|x| x.message));
                }
            }
        }
        other => println!("REFS forced own projection: {:?}", other.map(|r| r.map(|m| m.volume).map_err(|x| x.message))),
    }
}

#[test]
fn review_j_later_feature_and_tilt() {
    let mut e = MeshEngine::new();
    // A base sketch that refers to box B, a boss from it joined to B, then a later Fillet.
    let mut doc = Document::new();
    let b = box_at(&mut doc, 20., 0.);
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, solid_engine::Outline::Rect { center: [0., 10.], size: [6., 6.] }).unwrap();
    let (joined, _tool) = doc.extrude_on_body(CombineMode::Union, b, s, 3.).unwrap();
    let fillet = doc.fillet(joined, 1., vec![[10., 5., 0.]]);
    println!("LATER joined {joined} fillet {fillet:?} projection bodies {:?}", doc.projection_bodies(s, &HashSet::new()));
    if let Some(f) = fillet {
        match doc.sketch_projection_query(s, &[f], &HashSet::new(), &HashSet::new()).map(|q| e.build(&q)) {
            Some(Ok(m)) => {
                println!("LATER forced projection of the fillet: {} edges", m.sketch_edges.len());
                if let Some(edge) = m.sketch_edges.iter().find(|x| x.unique).cloned() {
                    let pt = doc.sketch_add_point(s, [30., 0.], &[]).unwrap();
                    let r = dimension_to(&mut doc, s, pt, &edge, 3.);
                    println!("LATER dimension to the later fillet's edge: {r:?}");
                }
            }
            other => println!("LATER forced: {:?}", other.map(|r| r.map(|m| m.volume).map_err(|x| x.message))),
        }
    }
    // A cylinder's rim seen edge on from the XY plane, then tilted by 0.001 degree.
    for tilt in [0., 0.001, 1.] {
        let mut doc = Document::new();
        let c = doc.add(ShapeKind::Cylinder);
        doc.set_shape(c, Shape::Cylinder { radius: 10., height: 20. });
        doc.set_position(c, [0., 0., 0.]);
        doc.set_rotation(c, [tilt, 0., 0.]);
        let s = doc.add_sketch(Plane::Xy);
        let m = query(&doc, s, &mut e);
        let rims: Vec<_> = m.sketch_edges.iter().filter(|x| x.name.description.contains("rim") || x.seen_edge_on).map(|x| format!("{} edge_on={} unique={} {:?}", x.name.description, x.seen_edge_on, x.unique, x.curve)).collect();
        println!("TILT {tilt}: {} edges; rims/edge-on: {:?}", m.sketch_edges.len(), rims);
    }
}

#[test]
fn review_j_rollback_lost_reference() {
    let mut doc = Document::new();
    let a = box_at(&mut doc, 20., -20.);
    let s = doc.add_sketch(Plane::Xy);
    let p = doc.sketch_add_point(s, [-8., 7.], &[]).unwrap();
    let mut e = MeshEngine::new();
    let edges = query(&doc, s, &mut e);
    let right = line(&edges, 0, -10., |x| x.source == Some(a) && x.unique).unwrap();
    dimension_to(&mut doc, s, p, &right, 2.).unwrap();
    let tool = box_at(&mut doc, 6., -10.);
    doc.set_shape(tool, Shape::Box { width: 6., height: 20., depth: 20. });
    let cut = doc.combine(CombineMode::Cut, &[a, tool]).unwrap();
    let live = query(&doc, s, &mut e);
    println!("ROLL live: {:?}", live.sketch_error.as_ref().map(|x| x.message.clone()));
    let rolled: HashSet<_> = [cut].into();
    let bodies = doc.projection_bodies(s, &rolled);
    let m = e.build(&doc.sketch_projection_query(s, &bodies, &rolled, &HashSet::new()).unwrap()).unwrap();
    println!("ROLL rolled back before the cut: bodies {bodies:?} error {:?} p {:?}", m.sketch_error.as_ref().map(|x| x.message.clone()), xy(&m, p));
    // Widen box a while rolled back: does the point follow?
    doc.set_shape(a, Shape::Box { width: 24., height: 10., depth: 10. });
    let m = e.build(&doc.sketch_projection_query(s, &bodies, &rolled, &HashSet::new()).unwrap()).unwrap();
    println!("ROLL rolled back, a widened to 24: error {:?} p {:?} (want x = -6)", m.sketch_error.as_ref().map(|x| x.message.clone()), xy(&m, p));
}
