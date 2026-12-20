use makepad_csg_brep::curve::curve::CurveKind;
use makepad_csg_brep::kernel::{Kernel, KernelOptions};
use makepad_csg_brep::topology::{brep::p1, edge};
use makepad_csg_cad::Tolerance;
use solid_engine::*;
use solid_model::{Document, ItemId, Kind};
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::fs;
use std::path::Path;
use std::time::Duration;

fn descendants(doc: &Document, start: ItemId) -> Vec<(ItemId, String, &'static str)> {
    let mut users: HashMap<ItemId, Vec<ItemId>> = HashMap::new();
    for item in doc.items() {
        let mut ins = Vec::new();
        match &item.kind {
            Kind::Extrude { sketch, .. } => ins.push(*sketch),
            Kind::Revolve { sketch, .. } => ins.push(*sketch),
            Kind::Rib { source, sketch, .. } => { ins.push(*source); ins.push(*sketch); }
            Kind::Sweep { profile, path } => { ins.push(*profile); ins.push(*path); }
            Kind::Loft { sections } => ins.extend(sections.iter().copied()),
            Kind::Fillet { source, .. }
            | Kind::Chamfer { source, .. }
            | Kind::Shell { source, .. }
            | Kind::Pattern { source, .. }
            | Kind::Mirror { source, .. } => ins.push(*source),
            Kind::Hole { source, sketch, .. } => {
                ins.push(*source);
                if let Some(sk) = sketch { ins.push(*sk); }
            }
            Kind::Combine { inputs, .. } => ins.extend(inputs.iter().copied()),
            _ => {}
        }
        for id in ins {
            users.entry(id).or_default().push(item.id);
        }
    }
    let kind_name = |k: &Kind| -> &'static str {
        match k {
            Kind::Imported(_) => "Imported",
            Kind::Shape(_) => "Shape",
            Kind::Sketch(_) => "Sketch",
            Kind::Plane(_) => "Plane",
            Kind::Extrude { .. } => "Extrude",
            Kind::Rib { .. } => "Rib",
            Kind::Sweep { .. } => "Sweep",
            Kind::Loft { .. } => "Loft",
            Kind::Revolve { .. } => "Revolve",
            Kind::Fillet { .. } => "Fillet",
            Kind::Chamfer { .. } => "Chamfer",
            Kind::Shell { .. } => "Shell",
            Kind::Hole { .. } => "Hole",
            Kind::Pattern { .. } => "Pattern",
            Kind::Mirror { .. } => "Mirror",
            Kind::Combine { .. } => "Combine",
        }
    };
    let mut visited = HashSet::new();
    let mut stack = vec![start];
    let mut out = Vec::new();
    while let Some(id) = stack.pop() {
        if let Some(nexts) = users.get(&id) {
            for &n in nexts {
                if visited.insert(n) {
                    if let Some(it) = doc.item(n) {
                        out.push((n, it.name.clone(), kind_name(&it.kind)));
                    }
                    stack.push(n);
                }
            }
        }
    }
    out
}

fn arc_metrics(center: P2, start: P2, end: P2, clockwise: bool) -> Option<(f64, f64, f64, f64)> {
    let r = (start[0] - center[0]).hypot(start[1] - center[1]);
    if !r.is_finite() || r <= 0. { return None; }
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    let sweep = if clockwise {
        (a0 - a1).rem_euclid(TAU)
    } else {
        (a1 - a0).rem_euclid(TAU)
    };
    let chord = (end[0] - start[0]).hypot(end[1] - start[1]);
    let sag = r * (1. - (sweep / 2.).cos());
    Some((chord, r, sweep, sag))
}

fn exact_nurbs_flattens(sweep: f64) -> bool {
    let narcs = (sweep / FRAC_PI_2).ceil().max(1.0);
    let dtheta = sweep / narcs;
    dtheta.sin().powi(2) < 1e-12
}

fn main() {
    let root = Path::new("/Users/edwardtan/git/solid-new/.worktrees/new/agyD");
    let list_path = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/tracked_solids.txt";
    let list = fs::read_to_string(list_path).unwrap();
    let tol = Tolerance { min_segments: 72, ..Default::default() };

    let mut total_files = 0usize;
    let mut open_ok = 0usize;
    let mut files_with_arcs = 0usize;
    let mut total_arcs = 0usize;
    let mut tri_flat_arcs = 0usize;
    let mut exact_flat_arcs = 0usize;
    let mut high_r_arcs = 0usize;
    let mut min_sweep_non_arc6 = f64::INFINITY;
    let mut min_sweep_non_arc6_info = String::new();
    let mut imported_count = 0usize;
    let mut imported_edges = 0usize;
    let mut imported_shallow_arcs = 0usize;
    let mut imported_splines = 0usize;

    let mut hits: Vec<String> = Vec::new();
    let mut eng = MeshEngine::new();

    for rel in list.lines() {
        if rel.is_empty() { continue; }
        total_files += 1;
        let path = root.join(rel);
        let Ok(doc) = Document::open(&path) else { continue };
        open_ok += 1;
        let mut file_has_arc = false;
        for item in doc.items() {
            match &item.kind {
                Kind::Imported(_) => {
                    imported_count += 1;
                    if let Some(s) = doc.solid_of(item.id) {
                        let mut sf = StepFile::default();
                        if sf.add(&item.name, &s, [0.; 3], [0.; 3]).is_ok() {
                            if let Ok(bytes) = sf.finish() {
                                let txt = String::from_utf8_lossy(&bytes);
                                imported_edges += txt.matches("EDGE_CURVE(").count();
                                imported_splines += txt.matches("B_SPLINE_CURVE").count();
                                // Check CIRCLE radii in STEP: CIRCLE('',#id,RADIUS)
                                for part in txt.split("CIRCLE(").skip(1) {
                                    if let Some(end) = part.find(')') {
                                        let args = &part[..end];
                                        if let Some(r_str) = args.rsplit(',').next() {
                                            if let Ok(r) = r_str.trim().parse::<f64>() {
                                                if r > 50_000. {
                                                    imported_shallow_arcs += 1;
                                                    let desc = descendants(&doc, item.id);
                                                    let feats: Vec<&str> = desc.iter().map(|x| x.2).collect();
                                                    hits.push(format!("IMPORTED\t{rel}\t{}\tR={r:.3}\tfeats={}", item.name, feats.join(",")));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Kind::Sketch(sk) => {
                    let g = sk.geometry();
                    let pts: HashMap<u32, P2> = g.points.iter().copied().collect();
                    let desc = descendants(&doc, item.id);
                    let feats: Vec<&str> = desc.iter().map(|x| x.2).collect();
                    let feat_str = if feats.is_empty() { "none".to_owned() } else { feats.join(",") };
                    let in_outline: HashSet<u32> = sk.outlines.iter().flat_map(|(_, cs)| cs.iter().copied()).collect();
                    for &(cid, curve) in &g.curves {
                        if let Curve::Arc { center, start, end, clockwise } = curve {
                            let (Some(&c), Some(&s), Some(&e)) = (pts.get(&center), pts.get(&start), pts.get(&end)) else { continue };
                            let Some((chord, r, sweep, sag)) = arc_metrics(c, s, e, clockwise) else { continue };
                            file_has_arc = true;
                            total_arcs += 1;
                            let segs = tol.segments(r, sweep);
                            let tri_flat = segs <= 1;
                            let exact_flat = exact_nurbs_flattens(sweep);
                            let high_r = r > 50_000.0;
                            if tri_flat { tri_flat_arcs += 1; }
                            if exact_flat { exact_flat_arcs += 1; }
                            if high_r { high_r_arcs += 1; }
                            if !rel.ends_with("arc6.solid") && sweep < min_sweep_non_arc6 {
                                min_sweep_non_arc6 = sweep;
                                min_sweep_non_arc6_info = format!(
                                    "{rel} | {} curve={cid} in_outline={} chord={chord:.6} R={r:.3} sweep={:.4}deg sag={sag:.4e} segs={segs} feats=[{feat_str}]",
                                    item.name, in_outline.contains(&cid), sweep.to_degrees()
                                );
                            }
                            if tri_flat || exact_flat || high_r {
                                hits.push(format!(
                                    "SKETCH\t{rel}\t{}\tcurve={cid}\tin_outline={}\tchord={chord:.6e}\tR={r:.3}\tsweep_deg={:.6e}\tsag={sag:.6e}\tsegs={segs}\ttri_flat={tri_flat}\texact_flat={exact_flat}\tfeats={feat_str}",
                                    item.name, in_outline.contains(&cid), sweep.to_degrees()
                                ));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if file_has_arc { files_with_arcs += 1; }
    }

    println!("=== Corrected Tracked .solid corpus scan ===");
    println!("total_files={total_files} open_ok={open_ok} files_with_arcs={files_with_arcs} total_arcs={total_arcs}");
    println!("tri_flat_arcs(segs<=1)={tri_flat_arcs} exact_flat_arcs(dtheta sin2<1e-12)={exact_flat_arcs} high_r_arcs(R>50000)={high_r_arcs}");
    println!("smallest_sweep_excluding_arc6: {min_sweep_non_arc6_info}");
    println!("imported_items={imported_count} imported_edges={imported_edges} imported_shallow_arcs={imported_shallow_arcs} imported_splines={imported_splines}");
    println!("hits ({}):", hits.len());
    for h in &hits { println!("  {h}"); }

    println!("\n=== STEP export + re-import probe on w=40 sag=0.001 ===");
    {
        let outline = Outline::Path {
            start: [0., 0.],
            segments: vec![
                Segment::Line { to: [40., 0.] },
                Segment::Line { to: [40., 20.] },
                Segment::Arc { through: [20., 20.001], to: [0., 20.] },
            ],
        };
        let ext = Solid::Extrude { profile: Profile { outlines: vec![outline] }, plane: Plane::Xy, height: 10., both: false };
        let mut step_file = StepFile::default();
        step_file.add("shallow_arc_block", &ext, [0.; 3], [0.; 3]).unwrap();
        let step_src = String::from_utf8(step_file.finish().unwrap()).unwrap();
        let has_bspline = step_src.contains("B_SPLINE_CURVE");
        let has_circle = step_src.contains("CIRCLE(");
        println!("  STEP exported len={} has_B_SPLINE_CURVE={has_bspline} has_CIRCLE={has_circle}", step_src.len());
        match ImportedBody::from_step_source(&step_src) {
            Ok(imp) => {
                let s_imp = Solid::Imported(imp);
                let mut e2 = MeshEngine::new();
                let m_imp = e2.build_within(&s_imp, Duration::from_secs(15)).unwrap();
                println!("  STEP re-import exact={} vol={:.9} faces={} flat_faces={}", m_imp.exact, m_imp.volume, m_imp.face_info.len(), m_imp.face_info.iter().filter(|f| f.normal.is_some()).count());
                // Also test preview mesh of imported body!
                let mut e_mesh = MeshEngine::mesh_only();
                let m_prev = e_mesh.build_within(&s_imp, Duration::from_secs(15)).unwrap();
                println!("  STEP preview exact={} vol={:.9} faces={} flat_faces={}", m_prev.exact, m_prev.volume, m_prev.face_info.len(), m_prev.face_info.iter().filter(|f| f.normal.is_some()).count());
                // Also test Shell 1open, 2open, 3open on imported STEP body!
                let ops = [
                    FacePick { point: [5., 5., 10.], normal: [0., 0., 1.] },
                    FacePick { point: [5., 5., 0.], normal: [0., 0., -1.] },
                    FacePick { point: [40., 5., 5.], normal: [1., 0., 0.] },
                ];
                for n in 1..=3 {
                    let sh = Solid::Shell { solid: s_imp.clone().into(), thickness: 2., open: ops[..n].to_vec() };
                    match e2.build_within(&sh, Duration::from_secs(15)) {
                        Ok(ms) => println!("  STEP shell_{n}open: exact={} vol={:.9} shown={} step={} reason={:?}", ms.exact, ms.volume, ms.shown_volume(0.).shown(), shown_step(ms.shown_volume(0.).error), ms.approximation_reason()),
                        Err(err) => println!("  STEP shell_{n}open: ERR {}", err.message),
                    }
                }
            }
            Err(err) => println!("  STEP re-import ERR: {err}"),
        }
    }

    let _ = (Kernel::new(&KernelOptions::default()), p1::edges, edge::curve, std::any::type_name::<CurveKind>());
}
