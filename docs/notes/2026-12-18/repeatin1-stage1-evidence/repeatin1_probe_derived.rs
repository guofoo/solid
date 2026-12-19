//! Tiny follow-up probe for derived faces (nested `SurfaceName.parents`: Chamfer bevel, Shell inner face).
use solid_engine::{FacePick, Mesh, MeshEngine, Outline, PickName, Plane, Plane3, SurfaceName, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, Kind, PatternKind};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const OUT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1";

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let solid = doc.tagged_solid_of(id).expect("solid");
    let m = engine.build_within(&solid, CPU).unwrap_or_else(|e| panic!("build {id}: {}", e.message));
    assert!(m.exact);
    m
}

fn fmt_surface(s: &SurfaceName) -> String {
    let mut out = format!("{}:{}", s.item, s.role);
    if let Some(c) = s.curve { out.push_str(&format!("#c{c}")); }
    if !s.parents.is_empty() {
        let ps: Vec<_> = s.parents.iter().map(fmt_surface).collect();
        out.push_str(&format!("[{}]", ps.join(",")));
    }
    out
}

fn fmt_pick(p: &PickName) -> String {
    let fs: Vec<_> = p.faces.iter().map(fmt_surface).collect();
    format!("faces=({})", fs.join(" | "))
}

fn collect_body_subtree(doc: &Document, id: ItemId, out: &mut HashSet<ItemId>) {
    let Some(item) = doc.item(id) else { return };
    if !item.is_body() || !out.insert(id) { return; }
    for inp in doc.inputs_of(id) { collect_body_subtree(doc, inp.id, out); }
}

fn repeated_items_for(doc: &Document, body: ItemId, whole_body: bool) -> HashSet<ItemId> {
    let mut out = HashSet::new();
    if whole_body { collect_body_subtree(doc, body, &mut out); return out; }
    if let Some(item) = doc.item(body) {
        if let Kind::Combine { inputs, .. } = &item.kind {
            for &t in inputs.iter().skip(1) { collect_body_subtree(doc, t, &mut out); }
        }
    }
    out
}

fn qualify_surface(f: &mut SurfaceName, repeat_id: u64, repeated: &HashSet<ItemId>) {
    if f.role.starts_with("instance ") || f.role.starts_with("outline ") || f.role == "section" { return; }
    if repeated.contains(&f.item) {
        f.parents.push(SurfaceName { item: repeat_id, role: "instance 0".into(), curve: None, parents: vec![] });
        f.parents.sort();
        return;
    }
    for p in &mut f.parents { qualify_surface(p, repeat_id, repeated); }
    f.parents.sort();
}

fn apply_rule(pick: &PickName, repeat_id: u64, repeated: &HashSet<ItemId>) -> PickName {
    let mut out = pick.clone();
    for f in &mut out.faces { qualify_surface(f, repeat_id, repeated); }
    if out.faces.len() == 2 && out.faces[0] > out.faces[1] {
        out.faces.swap(0, 1);
        if out.curve_labels.len() == 2 { out.curve_labels.swap(0, 1); }
    }
    out
}

#[test]
fn probe_derived_parents_depth() {
    let mut engine = MeshEngine::new();
    let mut out = vec![];

    // Case 1: Boss -> Chamfer 1 (size 2 on [-15,-15,20]) -> Hole 1 on Chamfer 1's bevel face!
    // (a) Wrap Boss (BELOW Chamfer 1): Chamfer 1's blend is ABOVE wrapper -> instance 0 goes INSIDE blend.parents!
    // (b) Wrap Chamfer 1 (whole_body=true, ABOVE Chamfer 1): Chamfer 1's blend is INSIDE wrapper -> instance 0 goes at TOP of blend.parents (NOT inside blend's children)!
    for (label, wrap_chamfer, whole_body) in [
        ("derived_chamfer_bevel_wrap_below_feature", false, false),
        ("derived_chamfer_bevel_wrap_below_whole", false, true),
        ("derived_chamfer_bevel_wrap_above_whole", true, true),
    ] {
        let mut doc = Document::new();
        let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s, 10.).unwrap();
        let m0 = build_exact(&mut engine, &doc, plate);
        let top = m0.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m0.sketch_support(top).unwrap();
        let fr = m0.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        let (u, v, _) = fr.axes();
        let d = [-20. - fr.position[0], -15. - fr.position[1], 10. - fr.position[2]];
        doc.try_sketch_add(sk, Outline::Rect { center: [d[0]*u[0]+d[1]*u[1]+d[2]*u[2], d[0]*v[0]+d[1]*v[1]+d[2]*v[2]], size: [10., 10.] }).unwrap();
        let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
        let mb = build_exact(&mut engine, &doc, boss);
        let ep = [-15., -15., 20.];
        let enm = mb.edge_name_at(mb.edge_at(ep).unwrap() as usize, ep).unwrap();
        let ch = doc.chamfer(boss, 3.0, vec![ep]).unwrap();
        doc.set_pick_names(ch, vec![Some(enm)]);
        let mch = build_exact(&mut engine, &doc, ch);
        let n_bevel: P3 = [std::f64::consts::FRAC_1_SQRT_2, 0., std::f64::consts::FRAC_1_SQRT_2];
        let p_bevel: P3 = [-16.5, -15., 18.5];
        let bf = mch.face_at(p_bevel, n_bevel).unwrap() as usize;
        let bnm = mch.face_name(bf).unwrap().clone();
        let at = FacePick { point: p_bevel, normal: n_bevel };
        let (at, bnm) = mch.anchored_hole_entry(&bnm, at).unwrap_or((at, bnm));
        let hole = doc.hole(ch, 2.0, Some(2.0), at).unwrap();
        doc.set_pick_names(hole, vec![Some(bnm.clone())]);

        let target = if wrap_chamfer { ch } else { boss };
        let step = if whole_body { 120. } else { 30. };
        let wrapper = doc.wrap_body(target, |dd| {
            let p = dd.pattern(target, PatternKind::Linear { axis: Axis::X, spacing: step, count: 2 })?;
            dd.set_whole_body(p, whole_body);
            Some(p)
        }).unwrap();
        let raw_ok = doc.build_history(hole, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let repeated = repeated_items_for(&doc, target, whole_body);
        let mut dp = Document::from_json(&doc.to_json()).unwrap();
        if !wrap_chamfer {
            let new_ch_picks: Vec<_> = dp.item(ch).unwrap().pick_names.iter().map(|p| p.as_ref().map(|n| apply_rule(n, wrapper, &repeated))).collect();
            dp.set_pick_names(ch, new_ch_picks);
        }
        let pred = apply_rule(&bnm, wrapper, &repeated);
        dp.set_pick_names(hole, vec![Some(pred.clone())]);
        let pred_builds = dp.build_history(hole, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let qid = if wrap_chamfer { wrapper } else { ch };
        let qm = build_exact(&mut engine, &dp, qid);
        let eng = qm.face_at(p_bevel, n_bevel).and_then(|f| qm.face_name(f as usize).cloned()).unwrap();
        let eq = pred.faces == eng.faces;
        out.push(format!("{label}\t{whole_body}\t0\ttrue\t{raw_ok}\t{eq}\t{pred_builds}\t{}\t{}\t{}\tderived blend face depth test", fmt_pick(&bnm), fmt_pick(&pred), fmt_pick(&eng)));
    }

    // Case 2: WholeBody -> Shell 1 (open top) -> Hole 1 on Shell 1's inner bottom face (`inner face` derived from bottom)!
    // (a) Wrap Extrude 1 (BELOW Shell 1) -> instance 0 goes INSIDE `inner face`'s parent!
    // (b) Wrap Shell 1 (ABOVE Shell 1) -> instance 0 goes at TOP of `inner face`'s parents!
    for (label, wrap_shell) in [
        ("derived_shell_inner_wrap_below_whole", false),
        ("derived_shell_inner_wrap_above_whole", true),
    ] {
        let mut doc = Document::new();
        let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
        let box1 = doc.extrude(s, 20.).unwrap();
        let m0 = build_exact(&mut engine, &doc, box1);
        let top = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
        let tf = m0.face_at(top.point, top.normal).unwrap() as usize;
        let tnm = m0.face_name(tf).unwrap().clone();
        let sh = doc.shell(box1, 2.0, Some(top)).unwrap();
        doc.set_pick_names(sh, vec![Some(tnm)]);
        let msh = build_exact(&mut engine, &doc, sh);
        let inner_pt = [-20., -15., 2.0];
        let inner_n = [0., 0., 1.];
        let inf = msh.face_at(inner_pt, inner_n).unwrap() as usize;
        let inm = msh.face_name(inf).unwrap().clone();
        let at = FacePick { point: inner_pt, normal: inner_n };
        let (at, inm) = msh.anchored_hole_entry(&inm, at).unwrap_or((at, inm));
        let hole = doc.hole(sh, 3.0, Some(1.0), at).unwrap();
        doc.set_pick_names(hole, vec![Some(inm.clone())]);

        let target = if wrap_shell { sh } else { box1 };
        let wrapper = doc.wrap_body(target, |dd| {
            dd.mirror_with_mode(target, Plane3::Xz, 0., true, true)
        }).unwrap();
        let raw_ok = doc.build_history(hole, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let repeated = repeated_items_for(&doc, target, true);
        let mut dp = Document::from_json(&doc.to_json()).unwrap();
        if !wrap_shell {
            let new_sh_picks: Vec<_> = dp.item(sh).unwrap().pick_names.iter().map(|p| p.as_ref().map(|n| apply_rule(n, wrapper, &repeated))).collect();
            dp.set_pick_names(sh, new_sh_picks);
        }
        let pred = apply_rule(&inm, wrapper, &repeated);
        dp.set_pick_names(hole, vec![Some(pred.clone())]);
        let pred_builds = dp.build_history(hole, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let qid = if wrap_shell { wrapper } else { sh };
        let qm = build_exact(&mut engine, &dp, qid);
        let eng = qm.face_at(inner_pt, inner_n).and_then(|f| qm.face_name(f as usize).cloned()).unwrap();
        let eq = pred.faces == eng.faces;
        out.push(format!("{label}\ttrue\t0\ttrue\t{raw_ok}\t{eq}\t{pred_builds}\t{}\t{}\t{}\tderived inner face depth test", fmt_pick(&inm), fmt_pick(&pred), fmt_pick(&eng)));
    }

    let path = format!("{OUT_DIR}/table_a_special.tsv");
    let mut existing = std::fs::read_to_string(&path).unwrap();
    for line in &out {
        println!("{line}");
        existing.push_str(line);
        existing.push('\n');
    }
    std::fs::write(&path, existing).unwrap();
}
