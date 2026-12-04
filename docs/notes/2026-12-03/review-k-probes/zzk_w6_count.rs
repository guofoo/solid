//! Review K, words6: the count one step to the side.
use super::*;

fn said(status: &str) -> Option<usize> {
    status.split(". ").find_map(|part| {
        let w: Vec<_> = part.split_whitespace().collect();
        match w.as_slice() { [n, "features", "wait", ..] | [n, "feature", "waits", ..] => n.parse().ok(), _ => None }
    })
}
fn report(label: &str, seen: &[(String, Vec<String>)]) {
    let mut bad = Vec::new();
    for (i, (status, rows)) in seen.iter().enumerate() {
        let shown = rows.iter().filter(|r| r.contains(" (waiting for ")).count();
        if let Some(n) = said(status) { if n != shown { bad.push(format!("#{i}: says {n}, tree {shown}: {status}")); } }
        if i > 0 && seen[i - 1].1 == *rows && said(&seen[i - 1].0) != said(status) && said(status).is_some() && said(&seen[i - 1].0).is_some() {
            bad.push(format!("#{i}: count changed {:?}->{:?} with the tree unchanged", said(&seen[i - 1].0), said(status)));
        }
    }
    let (status, rows) = seen.last().unwrap();
    let waiting = rows.iter().filter(|r| r.contains(" (waiting")).count();
    let failed: Vec<_> = rows.iter().filter(|r| r.contains("(failed")).collect();
    println!("W6C {label}: {} states; last status {status:?}; waiting rows {waiting}; failed {failed:?}; mismatches {bad:?}", seen.len());
}

#[test]
fn zzk_w6_count_to_the_side() {
    // The failure repaired by Undo: the count and the summary must go.
    let (mut cx, mut app) = bracket_with_a_satellite(false);
    break_first_profile(&mut app, &mut cx);
    report("broken", &round(&mut app, &mut cx));
    app.undo(&mut cx);
    report("repaired by Undo", &round(&mut app, &mut cx));
    // A later, unrelated edit after the failure: is a stale count left standing?
    let (mut cx, mut app) = bracket_with_a_satellite(false);
    break_first_profile(&mut app, &mut cx);
    report("broken", &round(&mut app, &mut cx));
    let b = app.s.doc.add(ShapeKind::Box); app.s.doc.set_position(b, [300., 0., 0.]); app.document_changed(&mut cx);
    report("then an unrelated Box", &round(&mut app, &mut cx));
    // A suppressed row among the waiting.
    let (mut cx, mut app) = bracket_with_a_satellite(false);
    break_first_profile(&mut app, &mut cx);
    report("broken", &round(&mut app, &mut cx));
    let hole = app.s.doc.items().iter().find(|i| i.name == "Hole 1").map(|i| i.id);
    if let Some(h) = hole { let r = app.s.doc.set_suppressed(h, true); app.document_changed(&mut cx); report(&format!("Hole 1 suppressed ({r})"), &round(&mut app, &mut cx)); }
    // Two parts failing at once: the satellite's own sketch broken too.
    let (mut cx, mut app) = bracket_with_a_satellite(false);
    let sat = app.s.doc.items().iter().rev().find(|i| matches!(i.kind, solid_model::Kind::Sketch(_))).map(|i| i.id).unwrap();
    let curve = app.s.doc.sketch_geometry(sat).unwrap().curves[0].0;
    let r = app.s.doc.sketch_remove_curve(sat, curve);
    break_first_profile(&mut app, &mut cx);
    report(&format!("first profile and the satellite's circle both broken ({:?})", r.map(|_| ())), &round(&mut app, &mut cx));
    // Undo while the round runs: break, then Undo before draining.
    let (mut cx, mut app) = bracket_with_a_satellite(true);
    break_first_profile(&mut app, &mut cx);
    app.take_built(&mut cx);
    app.undo(&mut cx);
    report("Undo while the round runs (plane)", &round(&mut app, &mut cx));
    // A wait three deep: a third part on the satellite's top face.
    let (mut cx, mut app) = bracket_with_a_satellite(false);
    let boss = app.s.doc.items().last().unwrap().id;
    {
        use solid_engine::Engine;
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(boss).unwrap()).unwrap();
        let face = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal == Some([0., 1., 0.]) && mesh.sketch_support(i).is_some());
        if let Some(face) = face {
            let (name, grid, plane) = mesh.sketch_support(face).unwrap();
            let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let s3 = app.s.doc.add_sketch(plane);
            let r = app.s.doc.attach_sketch(s3, boss, name, grid, plane, (frame.position, frame.rotation));
            app.s.doc.set_separate_body(s3, true);
            app.s.doc.try_sketch_add(s3, solid_engine::Outline::Circle { center: [0., 0.], radius: 1. }).unwrap();
            app.s.doc.extrude(s3, 3.).unwrap();
            app.document_changed(&mut cx);
            report(&format!("three deep, built ({:?})", r.map(|_| ())), &round(&mut app, &mut cx));
            break_first_profile(&mut app, &mut cx);
            report("three deep, first profile broken", &round(&mut app, &mut cx));
        } else { println!("W6C three deep: no top face on the boss"); }
    }
}
