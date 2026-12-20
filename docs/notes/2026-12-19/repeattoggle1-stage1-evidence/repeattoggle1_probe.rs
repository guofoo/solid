//! repeattoggle1, stage 1 measurement probe (decision N-500).
//! Generates:
//!   - toggle_rule.tsv (Table 2)
//!   - toggle_roundtrip.tsv (Table 5)
//!   - toggle_made_after.tsv (Table 3)
//!   - toggle_keep_off.tsv (Table 4)
//!   - toggle_nested_merged.tsv (Table 6)
use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, Outline, PickName, Plane, Plane3,
    Segment, SurfaceName, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind,
    PlaneFace, PlaneSupport, ReferencePlane,
};
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn out_dir() -> PathBuf {
    PathBuf::from("/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1")
}

fn build_exact(engine: &mut MeshEngine, doc: &Document, root: ItemId) -> Arc<Mesh> {
    let hb = doc.build_history(root, engine, &|| false).expect("history");
    for (id, row) in &hb.rows {
        assert!(row.failure.is_none(), "row {id} failed: {:?}", row.reason());
    }
    hb.rows[&root].mesh.clone().expect("mesh")
}

fn eval_doc(engine: &mut MeshEngine, doc: &Document, root: ItemId, plane_id: Option<ItemId>) -> (bool, Option<Arc<Mesh>>, HashSet<ItemId>, String) {
    let hb = doc.build_history(root, engine, &|| false).expect("history");
    let mut errs: Vec<(u64, String)> = hb
        .rows
        .iter()
        .filter_map(|(&id, r)| r.reason().map(|s| (id, s.replace(['\t', '\n'], " "))))
        .collect();
    let mut failed_ids: HashSet<ItemId> = errs.iter().map(|(id, _)| *id).collect();
    if let Some(pid) = plane_id {
        if let Some(q) = doc.reference_plane_query(pid) {
            match engine.build_within(&q, CPU) {
                Ok(pm) => {
                    if let Some(se) = pm.sketch_error.as_ref() {
                        errs.push((pid, se.message.replace(['\t', '\n'], " ")));
                        failed_ids.insert(pid);
                    }
                }
                Err(e) => {
                    errs.push((pid, e.message.replace(['\t', '\n'], " ")));
                    failed_ids.insert(pid);
                }
            }
        }
    }
    errs.sort_by_key(|(id, _)| *id);
    let ok = errs.is_empty();
    let mesh = hb.rows.get(&root).and_then(|r| r.mesh.clone());
    let msg = errs.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join(" || ");
    (ok, mesh, failed_ids, msg)
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn near_pt(a: P3, b: P3, tol: f64) -> bool {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() <= tol
}

fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [pt[0] - fr.position[0], pt[1] - fr.position[1], pt[2] - fr.position[2]];
    [
        d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
        d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
    ]
}

fn fmt_surf(s: &SurfaceName) -> String {
    let mut out = format!("{}:{}", s.item, s.role);
    if let Some(c) = s.curve {
        out.push_str(&format!("#c{c}"));
    }
    if !s.parents.is_empty() {
        let ps: Vec<String> = s.parents.iter().map(fmt_surf).collect();
        out.push('[');
        out.push_str(&ps.join(","));
        out.push(']');
    }
    out
}

fn fmt_pick(p: &PickName) -> String {
    let fs: Vec<String> = p.faces.iter().map(fmt_surf).collect();
    if p.ends.is_empty() {
        fs.join("|")
    } else {
        let es: Vec<String> = p
            .ends
            .iter()
            .map(|e| e.iter().map(fmt_surf).collect::<Vec<_>>().join(","))
            .collect();
        format!("{}({};{})", fs.join("|"), es.join("/"), p.split_junction)
    }
}

fn picks_equal(a: &PickName, b: &PickName) -> bool {
    a.faces == b.faces
        && a.ends == b.ends
        && a.split_junction == b.split_junction
        && a.piece_beside == b.piece_beside
}

fn doc_picks_snapshot(doc: &Document) -> Vec<(ItemId, Vec<Option<PickName>>)> {
    let mut v: Vec<(ItemId, Vec<Option<PickName>>)> = doc
        .items()
        .iter()
        .map(|i| (i.id, i.pick_names.clone()))
        .collect();
    v.sort_by_key(|(id, _)| *id);
    v
}

fn doc_picks_equal(a: &Document, b: &Document) -> bool {
    let sa = doc_picks_snapshot(a);
    let sb = doc_picks_snapshot(b);
    if sa.len() != sb.len() {
        return false;
    }
    sa.iter().zip(&sb).all(|((ia, pa), (ib, pb))| {
        ia == ib
            && pa.len() == pb.len()
            && pa.iter().zip(pb).all(|(x, y)| match (x, y) {
                (None, None) => true,
                (Some(x), Some(y)) => picks_equal(x, y),
                _ => false,
            })
    })
}

fn blends_of(m: &Mesh) -> Vec<P3> {
    let mut out = Vec::new();
    for (i, n) in m.face_names.iter().enumerate() {
        if let Some(p) = n {
            if p.faces.iter().any(|f| f.role == "blend") {
                out.push(m.face_info[i].middle);
            }
        }
    }
    out
}

// ---------- Candidate Law R(e) helpers (pure probe, zero source edits) ----------

fn repeated_items_for(doc: &Document, body: ItemId, whole_body: bool) -> HashSet<ItemId> {
    fn collect_body_subtree(doc: &Document, id: ItemId, out: &mut HashSet<ItemId>) {
        let Some(item) = doc.item(id) else { return };
        if !item.is_body() || !out.insert(id) {
            return;
        }
        for inp in doc.inputs_of(id) {
            collect_body_subtree(doc, inp.id, out);
        }
    }
    let mut out = HashSet::new();
    if whole_body {
        collect_body_subtree(doc, body, &mut out);
        return out;
    }
    let mut cur = body;
    loop {
        let Some(item) = doc.item(cur) else { return out };
        if item.suppressed {
            return out;
        }
        if item.kind.whole_body() == Some(false) {
            let Some(inp) = doc.inputs_of(cur).first().map(|i| i.id) else { return out };
            cur = inp;
            continue;
        }
        match &item.kind {
            Kind::Combine { mode: CombineMode::Union | CombineMode::Cut, inputs, .. } => {
                for &tool in inputs.iter().skip(1) {
                    collect_body_subtree(doc, tool, &mut out);
                }
            }
            Kind::Hole { .. } | Kind::Rib { .. } => {
                out.insert(item.id);
            }
            _ => {}
        }
        return out;
    }
}

fn surf_has_copy_of(s: &SurfaceName, repeat_id: u64) -> bool {
    if s.item == repeat_id {
        if let Some(slot) = s.role.strip_prefix("instance ").and_then(|n| n.parse::<u32>().ok()) {
            if slot >= 1 {
                return true;
            }
        }
    }
    s.parents.iter().any(|p| surf_has_copy_of(p, repeat_id))
}

fn pick_has_copy_of(p: &PickName, repeat_id: u64) -> bool {
    p.faces.iter().any(|f| surf_has_copy_of(f, repeat_id))
        || p.ends.iter().flatten().any(|f| surf_has_copy_of(f, repeat_id))
}

/// Strip `(repeat_id, instance 0)` from every surface whose item is in `strip_items` (or all if `strip_items` is None).
fn surf_strip_orig(s: &mut SurfaceName, repeat_id: u64, strip_items: Option<&HashSet<u64>>) -> bool {
    if s.role.starts_with("instance ") || s.role.starts_with("outline ") || s.role == "section" {
        return false;
    }
    let mut changed = false;
    let should_strip_here = strip_items.map_or(true, |set| set.contains(&s.item));
    if should_strip_here {
        let before = s.parents.len();
        s.parents.retain(|p| !(p.item == repeat_id && p.is_original_instance()));
        if s.parents.len() != before {
            changed = true;
        }
    }
    for parent in &mut s.parents {
        changed |= surf_strip_orig(parent, repeat_id, strip_items);
    }
    if changed {
        s.parents.sort();
    }
    changed
}

fn pick_strip_orig(pick: &mut PickName, repeat_id: u64, strip_items: Option<&HashSet<u64>>) -> bool {
    let mut changed = false;
    for face in &mut pick.faces {
        changed |= surf_strip_orig(face, repeat_id, strip_items);
    }
    let mut ends_changed = false;
    for (slot, end) in pick.ends.iter_mut().enumerate() {
        let beside = (slot == 0 && pick.faces.len() == 1)
            .then(|| {
                pick.piece_beside.and_then(|i| end.get(i)).map(|f| {
                    let mut c = f.clone();
                    surf_strip_orig(&mut c, repeat_id, strip_items);
                    c
                })
            })
            .flatten();
        let mut this_end = false;
        for face in end.iter_mut() {
            this_end |= surf_strip_orig(face, repeat_id, strip_items);
        }
        if this_end {
            end.sort();
            end.dedup();
            if let Some(target) = beside {
                pick.piece_beside = end.iter().position(|f| f == &target);
            }
            ends_changed = true;
        }
    }
    changed |= ends_changed;
    if !changed {
        return false;
    }
    if pick.faces.len() == 2 && pick.faces[0] > pick.faces[1] {
        pick.faces.swap(0, 1);
        if pick.curve_labels.len() == 2 {
            pick.curve_labels.swap(0, 1);
        }
        if let Some(first) = pick.corner_first() {
            let ends0 = pick.ends[0].clone();
            pick.set_corner(!first, ends0);
        }
    }
    if pick.faces.len() == 2 && pick.corner_first().is_none() {
        pick.ends.sort();
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RuleVariant {
    /// Drafted R(e): only rows standing before toggle; re-applies wrap_body for new setting
    /// (strips instance 0 on keep: true->false; skips failed rows on keep: false->true).
    StrictRe,
    /// Pure-document delta + keep-preserves-mark:
    /// - Whole body toggle: adds instance 0 ONLY for `new \ old`, strips instance 0 ONLY for `old \ new`;
    /// - Keep true->false: leaves instance 0 untouched (fails while keep=false, recovers on false->true);
    /// - Keep false->true: qualifies unmarked non-copy picks on `new_repeated`;
    /// - Always skips picks carrying `instance k` (k >= 1) of `wrapper`.
    DeltaRe,
}

fn slots_seeing_wrapper(doc: &Document, wrapper: ItemId) -> Vec<(ItemId, Vec<usize>)> {
    let mut above = HashSet::new();
    let mut cur = doc.parent_of(wrapper);
    while let Some(id) = cur {
        if !above.insert(id) {
            break;
        }
        cur = doc.parent_of(id);
    }
    let sees = |t: ItemId| t == wrapper || above.contains(&t);
    let mut result = Vec::new();
    for item in doc.items() {
        if item.pick_names.is_empty() {
            continue;
        }
        let slots: Vec<usize> = if above.contains(&item.id) {
            (0..item.pick_names.len()).collect()
        } else {
            match &item.kind {
                Kind::Sketch(sk) => {
                    let support = sk.attachment.as_ref().map(|a| a.target);
                    let mut s = Vec::new();
                    if support.is_some_and(&sees) {
                        s.push(0);
                        for idx in 0..sk.part_curves.len() {
                            s.push(idx + 1);
                        }
                    }
                    s
                }
                Kind::Plane(plane) => plane
                    .support
                    .faces()
                    .iter()
                    .enumerate()
                    .filter_map(|(slot, face)| sees(face.target).then_some(slot))
                    .collect(),
                _ => Vec::new(),
            }
        };
        if !slots.is_empty() {
            result.push((item.id, slots));
        }
    }
    result
}

/// Apply a whole_body or keep_original toggle together with candidate rule `variant` inside ONE Undo group.
fn toggle_with_rule(
    doc: &mut Document,
    wrapper: ItemId,
    new_whole: Option<bool>,
    new_keep: Option<bool>,
    failed_before: &HashSet<ItemId>,
    variant: RuleVariant,
) -> bool {
    let Some(item) = doc.item(wrapper).cloned() else { return false };
    let (body, old_whole, old_keep, mirror_plane_off) = match item.kind {
        Kind::Pattern { source, whole_body, .. } => (source, whole_body, true, None),
        Kind::Mirror { source, whole_body, plane, offset, keep } => (source, whole_body, keep, Some((plane, offset))),
        _ => return false,
    };
    let target_whole = new_whole.unwrap_or(old_whole);
    let target_keep = new_keep.unwrap_or(old_keep);
    if target_whole == old_whole && target_keep == old_keep {
        return true;
    }

    let old_rep = if old_keep { repeated_items_for(doc, body, old_whole) } else { HashSet::new() };
    let new_rep = if target_keep { repeated_items_for(doc, body, target_whole) } else { HashSet::new() };
    let added: HashSet<ItemId> = new_rep.difference(&old_rep).copied().collect();
    let removed: HashSet<ItemId> = old_rep.difference(&new_rep).copied().collect();
    let targets = slots_seeing_wrapper(doc, wrapper);

    doc.begin_group();
    let ok = if let Some(w) = new_whole {
        doc.set_whole_body(wrapper, w)
    } else if let (Some(k), Some((plane, off))) = (new_keep, mirror_plane_off) {
        doc.set_mirror(wrapper, plane, off, k)
    } else {
        false
    };
    if !ok {
        doc.end_group();
        return false;
    }

    if !item.suppressed {
        for (id, slots) in targets {
            if variant == RuleVariant::StrictRe && failed_before.contains(&id) {
                continue;
            }
            let mut picks = doc.item(id).unwrap().pick_names.clone();
            let mut any_changed = false;
            for slot in slots {
                let Some(Some(pick)) = picks.get_mut(slot) else { continue };
                if pick_has_copy_of(pick, wrapper) {
                    continue;
                }
                match variant {
                    RuleVariant::StrictRe => {
                        if !removed.is_empty() {
                            any_changed |= pick_strip_orig(pick, wrapper, Some(&removed));
                        }
                        if !new_rep.is_empty() {
                            any_changed |= pick.qualify_for_inserted_repeat(wrapper, &new_rep);
                        }
                    }
                    RuleVariant::DeltaRe => {
                        if new_whole.is_some() {
                            if target_keep {
                                if !removed.is_empty() {
                                    any_changed |= pick_strip_orig(pick, wrapper, Some(&removed));
                                }
                                if !added.is_empty() {
                                    any_changed |= pick.qualify_for_inserted_repeat(wrapper, &added);
                                }
                            }
                        } else if let Some(k) = new_keep {
                            if k {
                                // keep: false -> true: qualify unmarked non-copy picks on new_rep
                                if !new_rep.is_empty() {
                                    any_changed |= pick.qualify_for_inserted_repeat(wrapper, &new_rep);
                                }
                            }
                            // keep: true -> false: leave instance 0 untouched so true->false->true recovers cleanly
                        }
                    }
                }
            }
            if any_changed {
                doc.set_pick_names(id, picks);
            }
        }
    }
    doc.end_group();
    true
}

// ---------- Stock & Geometry builders (matching repeatin1.rs) ----------

fn make_plate(doc: &mut Document, h: f64) -> ItemId {
    let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
    doc.extrude(s, h).unwrap()
}

fn boss_at(doc: &mut Document, engine: &mut MeshEngine, cx: f64, cy: f64) -> (ItemId, ItemId) {
    let plate = make_plate(doc, 10.);
    let m = build_exact(engine, doc, plate);
    let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(top).unwrap();
    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
    doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [cx, cy, 10.]), size: [10., 10.] }).unwrap();
    let (u, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
    (plate, u)
}

fn chamfer_at(engine: &mut MeshEngine, doc: &mut Document, body: ItemId, size: f64, pt: P3) -> ItemId {
    let m = build_exact(engine, doc, body);
    let e = m.edge_at(pt).unwrap_or_else(|| panic!("no edge at {pt:?}")) as usize;
    let n = m.edge_name_at(e, pt).unwrap();
    let id = doc.chamfer(body, size, vec![pt]).unwrap();
    doc.set_pick_names(id, vec![Some(n)]);
    id
}

fn fillet_at(engine: &mut MeshEngine, doc: &mut Document, body: ItemId, r: f64, pt: P3) -> ItemId {
    let m = build_exact(engine, doc, body);
    let e = m.edge_at(pt).unwrap_or_else(|| panic!("no edge at {pt:?}")) as usize;
    let n = m.edge_name_at(e, pt).unwrap();
    let id = doc.fillet(body, r, vec![pt]).unwrap();
    doc.set_pick_names(id, vec![Some(n)]);
    id
}

fn linear_x(doc: &mut Document, body: ItemId, spacing: f64, count: u32, whole_body: bool) -> ItemId {
    let p = doc.pattern(body, PatternKind::Linear { axis: Axis::X, spacing, count }).unwrap();
    if doc.item(p).unwrap().kind.whole_body() != Some(whole_body) {
        doc.set_whole_body(p, whole_body);
    }
    p
}

#[derive(Clone, Copy, Debug)]
enum Stock {
    Boss,
    Pocket,
    Hole,
    Rib,
    WholeBody,
    BossInLinear,
    BossInMirror,
    HoleInLinear,
    WholeInLinear,
}

impl Stock {
    const ALL: [Self; 9] = [
        Self::Boss, Self::Pocket, Self::Hole, Self::Rib, Self::WholeBody,
        Self::BossInLinear, Self::BossInMirror, Self::HoleInLinear, Self::WholeInLinear,
    ];
    fn base_volume(self) -> f64 {
        match self {
            Self::Boss => 101_000.,
            Self::Pocket => 199_200.,
            Self::Hole => 200_000. - 200. * PI,
            Self::Rib => 100_072.,
            Self::WholeBody => 5_120.,
            Self::BossInLinear | Self::BossInMirror => 102_000.,
            Self::HoleInLinear => 200_000. - 400. * PI,
            Self::WholeInLinear => 10_240.,
        }
    }
    fn copy_delta(self, whole_body: bool) -> f64 {
        if whole_body {
            self.base_volume()
        } else {
            match self {
                Self::Boss => 1_000.,
                Self::Pocket => -800.,
                Self::Hole => -200. * PI,
                Self::Rib => 72.,
                Self::BossInLinear | Self::BossInMirror => 2_000.,
                Self::HoleInLinear => -400. * PI,
                Self::WholeBody | Self::WholeInLinear => unreachable!(),
            }
        }
    }
    fn can_feature_repeat(self) -> bool {
        !matches!(self, Self::WholeBody | Self::WholeInLinear)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rep {
    Linear1D,
    Linear2D,
    Circular,
    Mirror,
}

impl Rep {
    fn extra_copies(self) -> f64 {
        match self {
            Self::Linear2D => 3.,
            Self::Linear1D | Self::Circular | Self::Mirror => 1.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TargetKind {
    RepeatedOnly,
    RestOfBody,
    BetweenTwo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LaterRow {
    Fillet,
    Chamfer,
    HoleFace,
    HoleTwoEdges,
    SketchFaceExtrude,
    SketchFollowsEdge,
    ShellOpen,
    UpToFace,
    PlaneDirect,
    PlaneAboveFinish,
}

struct StockGeom {
    body: ItemId,
    rep_face: (P3, P3),
    rep_edge: P3,
    rep_edge2: Option<(P3, P3)>,
    rest_face: Option<(P3, P3)>,
    rest_edge: Option<P3>,
    rest_edge2: Option<P3>,
    between_edge: Option<P3>,
    between_edge2: Option<P3>,
    between_hole_pt: Option<P3>,
}

fn make_stock(doc: &mut Document, engine: &mut MeshEngine, stock: Stock) -> StockGeom {
    match stock {
        Stock::Boss => {
            let (_, body) = boss_at(doc, engine, -20., -15.);
            StockGeom {
                body,
                rep_face: ([-20., -15., 20.], [0., 0., 1.]),
                rep_edge: [-15., -15., 20.],
                rep_edge2: Some(([-15., -15., 20.], [-20., -10., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]),
                between_edge: Some([-15., -15., 10.]),
                between_edge2: Some([-20., -10., 10.]),
                between_hole_pt: Some([-5., -5., 10.]),
            }
        }
        Stock::Pocket => {
            let plate = make_plate(doc, 20.);
            let m = build_exact(engine, doc, plate);
            let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [-20., -15., 20.]), size: [10., 10.] }).unwrap();
            let (body, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -8.).unwrap();
            StockGeom {
                body,
                rep_face: ([-20., -15., 12.], [0., 0., 1.]),
                rep_edge: [-15., -15., 12.],
                rep_edge2: Some(([-15., -15., 12.], [-20., -10., 12.])),
                rest_face: Some(([35., 35., 20.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 20.]),
                rest_edge2: Some([0., 50., 20.]),
                between_edge: Some([-15., -15., 20.]),
                between_edge2: Some([-20., -10., 20.]),
                between_hole_pt: Some([-5., -5., 20.]),
            }
        }
        Stock::Hole => {
            let plate = make_plate(doc, 20.);
            let m = build_exact(engine, doc, plate);
            let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
            let f = m.face_at(at.point, at.normal).unwrap() as usize;
            let n = m.face_name(f).unwrap().clone();
            let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let body = doc.hole(plate, 10., Some(8.), at).unwrap();
            doc.set_pick_names(body, vec![Some(n)]);
            StockGeom {
                body,
                rep_face: ([-20., -15., 12.], [0., 0., 1.]),
                rep_edge: [-15., -15., 12.],
                rep_edge2: None,
                rest_face: Some(([35., 35., 20.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 20.]),
                rest_edge2: Some([0., 50., 20.]),
                between_edge: Some([-15., -15., 20.]),
                between_edge2: None,
                between_hole_pt: None,
            }
        }
        Stock::Rib => {
            let plate = make_plate(doc, 10.);
            let sk = doc.add_sketch_placed(Plane::Xz, [0., -15., 0.], [0.; 3]).unwrap();
            doc.sketch_add_path(
                sk,
                [-24., -10.],
                &[
                    Segment::Line { to: [-24., -14.5] },
                    Segment::Line { to: [-16., -14.5] },
                    Segment::Line { to: [-16., -10.] },
                ],
                &[],
            )
            .unwrap();
            let kind = Kind::Rib { source: plate, sketch: sk, thickness: 2., flipped: false };
            let body = doc.commit_built_section(doc.revision(), &kind).unwrap();
            StockGeom {
                body,
                rep_face: ([-20., -15., 14.5], [0., 0., 1.]),
                rep_edge: [-20., -14., 14.5],
                rep_edge2: None,
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]),
                between_edge: Some([-20., -14., 10.]),
                between_edge2: None,
                between_hole_pt: None,
            }
        }
        Stock::WholeBody => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
            let body = doc.extrude(s, 20.).unwrap();
            StockGeom {
                body,
                rep_face: ([-20., -15., 20.], [0., 0., 1.]),
                rep_edge: [-12., -15., 20.],
                rep_edge2: Some(([-12., -15., 20.], [-20., -7., 20.])),
                rest_face: None,
                rest_edge: None,
                rest_edge2: None,
                between_edge: None,
                between_edge2: None,
                between_hole_pt: None,
            }
        }
        Stock::BossInLinear => {
            let (_, body) = boss_at(doc, engine, -30., -30.);
            let p = linear_x(doc, body, 20., 2, false);
            StockGeom {
                body: p,
                rep_face: ([-30., -30., 20.], [0., 0., 1.]),
                rep_edge: [-25., -30., 20.],
                rep_edge2: Some(([-25., -30., 20.], [-30., -25., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]),
                between_edge: Some([-25., -30., 10.]),
                between_edge2: Some([-30., -25., 10.]),
                between_hole_pt: Some([-20., -20., 10.]),
            }
        }
        Stock::BossInMirror => {
            let (_, body) = boss_at(doc, engine, -30., -30.);
            let m = doc.mirror_with_mode(body, Plane3::Xz, -20., true, false).unwrap();
            StockGeom {
                body: m,
                rep_face: ([-30., -30., 20.], [0., 0., 1.]),
                rep_edge: [-25., -30., 20.],
                rep_edge2: Some(([-25., -30., 20.], [-30., -25., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]),
                between_edge: Some([-25., -30., 10.]),
                between_edge2: Some([-30., -25., 10.]),
                between_hole_pt: Some([-20., -20., 10.]),
            }
        }
        Stock::HoleInLinear => {
            let plate = make_plate(doc, 20.);
            let m = build_exact(engine, doc, plate);
            let at = FacePick { point: [-30., -30., 20.], normal: [0., 0., 1.] };
            let f = m.face_at(at.point, at.normal).unwrap() as usize;
            let n = m.face_name(f).unwrap().clone();
            let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let hole = doc.hole(plate, 10., Some(8.), at).unwrap();
            doc.set_pick_names(hole, vec![Some(n)]);
            let p = linear_x(doc, hole, 20., 2, false);
            StockGeom {
                body: p,
                rep_face: ([-30., -30., 12.], [0., 0., 1.]),
                rep_edge: [-25., -30., 12.],
                rep_edge2: None,
                rest_face: Some(([35., 35., 20.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 20.]),
                rest_edge2: Some([0., 50., 20.]),
                between_edge: Some([-25., -30., 20.]),
                between_edge2: None,
                between_hole_pt: None,
            }
        }
        Stock::WholeInLinear => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [-30., -30.], size: [16., 16.] }).unwrap();
            let b = doc.extrude(s, 20.).unwrap();
            let p = linear_x(doc, b, 20., 2, true);
            StockGeom {
                body: p,
                rep_face: ([-30., -30., 20.], [0., 0., 1.]),
                rep_edge: [-22., -30., 20.],
                rep_edge2: Some(([-22., -30., 20.], [-30., -22., 20.])),
                rest_face: None,
                rest_edge: None,
                rest_edge2: None,
                between_edge: None,
                between_edge2: None,
                between_hole_pt: None,
            }
        }
    }
}

/// Create repeat with geometry that is disjoint in BOTH feature AND whole-body modes!
/// For `whole_body` toggle tests, the plate is 100x100 so spacing=120 / mirror offset=60
/// keeps copies disjoint in whole-body mode too; for feature mode, we only need feature-copy
/// disjointness if we don't toggle to whole, OR for toggle tests on Boss/Pocket/Hole/Rib we use
/// spacing=120 / mirror Yz@60 / Circular center=[0,-200,0] so whole-body stays disjoint!
/// WAIT: in feature mode (`whole=false`), spacing=120 puts the boss OFF the 100x100 plate!
/// For a boss/pocket/hole/rib to be INSIDE the 100x100 plate in feature mode AND disjoint in
/// whole-body mode:
/// - Linear1D / Linear2D / Circular / Mirror with `spacing=30` / `Mirror Xz@0`:
///   - In `whole=false`: copies sit cleanly inside the 100x100 plate (disjoint!).
///   - In `whole=true`: the two 100x100 plates overlap (creating a 130x100 or 100x100 merged plate,
///     where the plate's top face merges into `common_surface`, and `x=+50` is buried for Linear1D +X!).
///   - Wait: if we use `plate` of size 100x100, in `whole=true` with `step=120`:
///     - In `whole=true`: plates are completely disjoint (`[-50..50]` and `[+70..+170]`).
///     - In `whole=false` (`step=120`): the copied boss lands at `x = +100` (OFF the 100x100 plate, floating or touching)!
///     - In `whole=false` (`Mirror Yz@60`): mirrored boss lands at `x = +140` (OFF the 100x100 plate — adds a separate lump for Boss, removes nothing for Pocket/Hole!).
///   - SO FOR `toggle_rule.tsv`, let's measure with `step=30` / `Mirror Xz@0` (wait: in `whole=true` with `Mirror Xz@0`, the 100x100 plate mirrors onto ITSELF `[-50..50] x [-50..50]`, whereas with `Mirror Yz@60`, the boss at `[-20,-15]` mirrors to `[+140,-15]` which is disjoint from plate!).
///   - Even better: for `whole_body` toggle tests where BOTH `whole=false` AND `whole=true` must be valid, disjoint, clean geometry with exact hand volumes:
///     use a 100x100 plate with `step = 120` (for Boss/Rib: floating copy adds `+1000`/`+72` in feature mode, `+101000`/`+100072` in whole mode!) OR a 240x240 plate? Wait: a 240x240 plate would still overlap at `step=120`!
///     No — ANY plate of width W overlapped by `step < W` overlaps in `whole=true`, and any `step > W` puts a pocket/hole copy OFF the plate in `whole=false`!
///     Let's check what happens on `Boss`, `Pocket`, `Hole`, `Rib` with `step = 120` / `Mirror Yz@60` vs `step = 30` / `Mirror Xz@0`:
///     - With `step = 120` / `Mirror Yz@60` / `Circular center=[0,-200,0]` (`wide=true`):
///       - `whole=true`: 100% disjoint plates AND features!
///       - `whole=false` on `Boss` / `Rib` / `BossInLinear` / `BossInMirror`: copied boss/rib is a disjoint solid (+1000 / +72)!
///       - `whole=false` on `Pocket` / `Hole` / `HoleInLinear`: copied cut lands off the plate (so copy removes 0 in feature mode, and removes full plate+cut in whole mode — STILL builds cleanly with exact hand volume!).
///     - AND with `step = 30` / `Mirror Xz@0` (`wide=false`):
///       - `whole=false`: 100% disjoint inside plate!
///       - `whole=true`: overlapping plates (merges top face `common_surface`!) — we ALSO test that in `toggle_nested_merged.tsv` (and `keep` toggles on `Mirror Xz@0` use `wide=false` when `whole=false` and `wide=true` when `whole=true`)!
fn create_repeat_for_toggle(doc: &mut Document, body: ItemId, rep: Rep, whole_body: bool, keep: bool, wide: bool, stock: Stock) -> Option<ItemId> {
    let nested = matches!(stock, Stock::BossInLinear | Stock::BossInMirror | Stock::HoleInLinear | Stock::WholeInLinear);
    let step = if wide { 120. } else if nested { 45. } else { 30. };
    match rep {
        Rep::Linear1D => Some(linear_x(doc, body, step, 2, whole_body)),
        Rep::Linear2D => {
            let p = doc.pattern(
                body,
                PatternKind::LinearGrid {
                    axis: Some(Axis::X),
                    spacing: step,
                    count: 2,
                    second: PatternDirection { axis: Axis::Y, spacing: step, count: 2 },
                },
            )?;
            if doc.item(p)?.kind.whole_body() != Some(whole_body) {
                doc.set_whole_body(p, whole_body);
            }
            Some(p)
        }
        Rep::Circular => {
            let center = if wide { [0., -200., 0.] } else { [0., 0., 0.] };
            let p = doc.pattern(body, PatternKind::Circular { axis: Axis::Z, center, angle: 90., count: 2 })?;
            if doc.item(p)?.kind.whole_body() != Some(whole_body) {
                doc.set_whole_body(p, whole_body);
            }
            Some(p)
        }
        Rep::Mirror => {
            let (plane, off) = if wide {
                (Plane3::Yz, 60.)
            } else if matches!(stock, Stock::BossInMirror) {
                (Plane3::Yz, 0.)
            } else {
                (Plane3::Xz, 0.)
            };
            doc.mirror_with_mode(body, plane, off, keep, whole_body)
        }
    }
}

fn hand_delta(stock: Stock, tk: TargetKind, later: LaterRow) -> f64 {
    let edge_len = match (stock, tk) {
        (Stock::WholeBody | Stock::WholeInLinear, _) => 16.,
        (_, TargetKind::RestOfBody) => 100.,
        (Stock::Rib, _) => 8.,
        _ => 10.,
    };
    let size = if matches!(stock, Stock::Rib) || tk == TargetKind::BetweenTwo { 0.5 } else { 1.0 };
    match later {
        LaterRow::Chamfer => match (stock, tk) {
            (Stock::Boss | Stock::BossInLinear | Stock::BossInMirror | Stock::Rib, TargetKind::BetweenTwo) => 0.5 * size * size * edge_len,
            (Stock::Pocket, TargetKind::RepeatedOnly) => 0.5 * size * size * edge_len,
            (Stock::Hole | Stock::HoleInLinear, TargetKind::RepeatedOnly) => PI * (5. - 1. / 3.),
            (Stock::Hole | Stock::HoleInLinear, TargetKind::BetweenTwo) => -2. * PI * (0.5 * 0.25) * (5. + 0.5 / 3.),
            _ => -0.5 * size * size * edge_len,
        },
        LaterRow::Fillet => match (stock, tk) {
            (Stock::Boss | Stock::BossInLinear | Stock::BossInMirror | Stock::Rib, TargetKind::BetweenTwo) => (1. - PI / 4.) * size * size * edge_len,
            (Stock::Pocket, TargetKind::RepeatedOnly) => (1. - PI / 4.) * size * size * edge_len,
            (Stock::Hole | Stock::HoleInLinear, TargetKind::RepeatedOnly) => {
                let (r_big, r) = (5., 1.);
                2. * PI * (r * r * (r_big - r / 2.) - (PI * r * r / 4.) * (r_big - r + 4. * r / (3. * PI)))
            }
            (Stock::Hole | Stock::HoleInLinear, TargetKind::BetweenTwo) => {
                let (r_big, r) = (5., 0.5);
                -2. * PI * (r * r * (r_big + r / 2.) - (PI * r * r / 4.) * (r_big + r - 4. * r / (3. * PI)))
            }
            _ => -(1. - PI / 4.) * size * size * edge_len,
        },
        LaterRow::HoleFace => {
            let r = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 0.75 } else { 1.5 };
            -PI * r * r * 4.
        }
        LaterRow::HoleTwoEdges => -9. * PI,
        LaterRow::SketchFaceExtrude | LaterRow::SketchFollowsEdge => 1.5 * 1.5 * PI * 3.,
        LaterRow::UpToFace => {
            let r = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 0.75 } else { 1.5 };
            let z = match (stock, tk) {
                (Stock::Pocket | Stock::Hole | Stock::HoleInLinear, TargetKind::RepeatedOnly) => 12.,
                (Stock::Rib, TargetKind::RepeatedOnly) => 14.5,
                (Stock::Boss | Stock::BossInLinear | Stock::BossInMirror | Stock::Rib, TargetKind::RestOfBody) => 10.,
                _ => 20.,
            };
            -r * r * PI * z
        }
        LaterRow::ShellOpen => match stock {
            Stock::Boss => -(98. * 98. * 8. + 8. * 8. * 11.),
            Stock::BossInLinear | Stock::BossInMirror => -(98. * 98. * 8. + 8. * 8. * 11. + 8. * 8. * 10.),
            Stock::WholeBody => -(14. * 14. * 19.),
            Stock::WholeInLinear => -(14. * 14. * 19. + 14. * 14. * 18.),
            _ => unreachable!(),
        },
        LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish => 12. * PI,
    }
}

fn hand_volume_after(stock: Stock, tk: TargetKind, later: LaterRow, rep: Rep, whole_body: bool, keep: bool, wide: bool) -> f64 {
    if matches!(later, LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish) {
        return 12. * PI;
    }
    let delta_later = hand_delta(stock, tk, later);
    if !keep {
        // Mirror keep=false: only mirrored copy exists (or unrepeated plate + mirrored feature)
        if whole_body {
            return stock.base_volume(); // later on original failed (or not applicable)
        } else {
            let base = if wide && matches!(stock, Stock::Pocket | Stock::Hole | Stock::HoleInLinear) {
                200_000. // cut mirrored off-plate removes nothing
            } else {
                stock.base_volume()
            };
            return if tk == TargetKind::RestOfBody { base + delta_later } else { base };
        }
    }
    let extra = rep.extra_copies();
    let vol_before = stock.base_volume() + delta_later;
    if later == LaterRow::ShellOpen {
        let extra_shell = match (stock, whole_body) {
            (Stock::Boss, false) => if wide { 1_000. - 8. * 8. * 8. } else { 1_000. - 8. * 8. * 10. },
            (Stock::Boss, true) => 101_000. - (98. * 98. * 8. + 8. * 8. * 10.),
            (Stock::BossInLinear | Stock::BossInMirror, false) => if wide { 2. * (1_000. - 8. * 8. * 8.) } else { 2. * (1_000. - 8. * 8. * 10.) },
            (Stock::BossInLinear | Stock::BossInMirror, true) => 102_000. - (98. * 98. * 8. + 2. * 8. * 8. * 10.),
            (Stock::WholeBody, true) => 5_120. - 14. * 14. * 18.,
            (Stock::WholeInLinear, true) => 2. * (5_120. - 14. * 14. * 18.),
            _ => unreachable!(),
        };
        return vol_before + extra * extra_shell;
    }
    // Wide feature-mode cut lands off the 100x100 plate and removes 0 volume!
    let copy_d = if !whole_body && wide && matches!(stock, Stock::Pocket | Stock::Hole | Stock::HoleInLinear) {
        0.
    } else {
        stock.copy_delta(whole_body)
    };
    vol_before + extra * copy_d
}

#[derive(Clone)]
enum Locator {
    Face(P3, P3),
    Edge(P3),
}

fn locate_on_mesh(m: &Mesh, loc: &Locator) -> Option<PickName> {
    match *loc {
        Locator::Face(pt, n) => m.face_name(m.face_at(pt, n)? as usize).cloned(),
        Locator::Edge(pt) => m.edge_name_at(m.edge_at(pt)? as usize, pt),
    }
}

struct BuiltLater {
    pick_item: ItemId,
    root: ItemId,
    plane_id: Option<ItemId>,
    locators: Vec<(usize, Locator)>,
    face_loc: Option<(P3, P3)>,
    edge_loc: Option<P3>,
    hole2_pt: Option<P3>,
}

fn build_later_on(
    engine: &mut MeshEngine,
    doc: &mut Document,
    g: &StockGeom,
    stock: Stock,
    tk: TargetKind,
    later: LaterRow,
) -> Option<BuiltLater> {
    let m0 = build_exact(engine, doc, g.body);
    let (face_loc, edge_loc, edge2_loc, hole2_pt) = match tk {
        TargetKind::RepeatedOnly => (Some(g.rep_face), Some(g.rep_edge), g.rep_edge2, Some(g.rep_face.0)),
        TargetKind::RestOfBody => (g.rest_face, g.rest_edge, g.rest_edge.zip(g.rest_edge2), g.rest_face.map(|x| x.0)),
        TargetKind::BetweenTwo => (g.rest_face, g.between_edge, g.between_edge.zip(g.between_edge2), g.between_hole_pt),
    };
    let size = if matches!(stock, Stock::Rib) || tk == TargetKind::BetweenTwo { 0.5 } else { 1.0 };
    let (pick_item, root, plane_id, locators) = match later {
        LaterRow::Fillet | LaterRow::Chamfer => {
            let ep = edge_loc?;
            let id = if later == LaterRow::Fillet {
                fillet_at(engine, doc, g.body, size, ep)
            } else {
                chamfer_at(engine, doc, g.body, size, ep)
            };
            (id, id, None, vec![(0, Locator::Edge(ep))])
        }
        LaterRow::HoleFace => {
            let (fp, fn_) = face_loc?;
            let at = FacePick { point: fp, normal: fn_ };
            let f = m0.face_at(fp, fn_)? as usize;
            let n = m0.face_name(f)?.clone();
            let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let dia = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 1.5 } else { 3. };
            let id = doc.hole(g.body, dia, Some(4.), at)?;
            doc.set_pick_names(id, vec![Some(n)]);
            (id, id, None, vec![(0, Locator::Face(fp, fn_))])
        }
        LaterRow::HoleTwoEdges => {
            let ((_, fn_), (e1p, e2p)) = face_loc.zip(edge2_loc)?;
            let hpt = hole2_pt?;
            let entry = FacePick { point: hpt, normal: fn_ };
            let f = m0.face_at(entry.point, entry.normal)? as usize;
            let face = m0.face_name(f)?.clone();
            let hp = HolePlacement::new(&m0, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face))?;
            let e1 = hp.edge_at(m0.edge_at(e1p)? as usize, e1p).ok()?;
            let e2 = hp.edge_at(m0.edge_at(e2p)? as usize, e2p).ok()?;
            let (at, picks) = hp.from_edges(&[e1, e2]).ok()?;
            let id = doc.hole(g.body, 3., Some(4.), at)?;
            doc.set_pick_names(id, picks);
            (id, id, None, vec![(0, Locator::Face(hpt, fn_)), (1, Locator::Edge(e1p)), (2, Locator::Edge(e2p))])
        }
        LaterRow::SketchFaceExtrude => {
            let (fp, fn_) = face_loc?;
            let f = m0.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m0.sketch_support(f)?;
            let fr = m0.resolve_sketch_plane(&n, &grid, plane).ok()?;
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, g.body, n, grid, plane, (fr.position, fr.rotation)).ok()?;
            doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).ok()?;
            let (root, _) = doc.extrude_on_body(CombineMode::Union, g.body, sk, 3.).ok()?;
            (sk, root, None, vec![(0, Locator::Face(fp, fn_))])
        }
        LaterRow::SketchFollowsEdge => {
            let ((fp, fn_), ep) = face_loc.zip(edge_loc)?;
            let f = m0.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m0.sketch_support(f)?;
            let fr = m0.resolve_sketch_plane(&n, &grid, plane).ok()?;
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, g.body, n.clone(), grid, plane, (fr.position, fr.rotation)).ok()?;
            let edges = m0.project_edges(&n, fr).ok()?;
            let enm = m0.edge_name_at(m0.edge_at(ep)? as usize, ep)?;
            let pe = edges.into_iter().find(|e| e.unique && e.name.faces == enm.faces && e.name.ends == enm.ends)?;
            let conv = doc.convert_edges(sk, &[pe], true).ok()?[0];
            doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, [fp[0] + 1., fp[1] + 1., fp[2]]), radius: 1.5 }).ok()?;
            let c_pt = doc.sketch_geometry(sk)?.curves.iter().find_map(|r| r.1.center())?;
            doc.sketch_constrain(sk, Constraint::DistanceToLine(c_pt, conv, 5.)).ok()?;
            let (root, _) = doc.extrude_on_body(CombineMode::Union, g.body, sk, 3.).ok()?;
            (sk, root, None, vec![(0, Locator::Face(fp, fn_)), (1, Locator::Edge(ep))])
        }
        LaterRow::ShellOpen => {
            let (fp, fn_) = face_loc?;
            let at = FacePick { point: fp, normal: fn_ };
            let f = m0.face_at(fp, fn_)? as usize;
            let n = m0.face_name(f)?.clone();
            let id = doc.shell(g.body, 1.0, Some(at))?;
            doc.set_pick_names(id, vec![Some(n)]);
            (id, id, None, vec![(0, Locator::Face(fp, fn_))])
        }
        LaterRow::UpToFace => {
            let (fp, fn_) = face_loc?;
            let f = m0.face_at(fp, fn_)? as usize;
            let n = m0.face_name(f)?.clone();
            let r = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 0.75 } else { 1.5 };
            let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3])?;
            doc.try_sketch_add(sk, Outline::Circle { center: [fp[0], fp[1]], radius: r }).ok()?;
            let (cut, _) = doc.extrude_on_body(CombineMode::Cut, g.body, sk, 5.).ok()?;
            doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).ok()?;
            (cut, cut, None, vec![(0, Locator::Face(fp, fn_))])
        }
        LaterRow::PlaneDirect => {
            let (fp, fn_) = face_loc?;
            let f = m0.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m0.sketch_support(f)?;
            let pid = doc.add_reference_plane(
                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: g.body, grid, plane }), offset: 5. },
                vec![n],
            ).ok()?;
            let sk = doc.add_sketch_on_plane(pid)?;
            doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).ok()?;
            let ext = doc.extrude(sk, 3.)?;
            (pid, ext, Some(pid), vec![(0, Locator::Face(fp, fn_))])
        }
        LaterRow::PlaneAboveFinish => {
            let (fp, fn_) = face_loc?;
            let far_ep = g.rest_edge.unwrap_or([g.rep_face.0[0] - 8., g.rep_face.0[1], 20.]);
            let ch = chamfer_at(engine, doc, g.body, 0.5, far_ep);
            let m2 = build_exact(engine, doc, ch);
            let f = m2.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m2.sketch_support(f)?;
            let pid = doc.add_reference_plane(
                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: ch, grid, plane }), offset: 5. },
                vec![n],
            ).ok()?;
            let sk = doc.add_sketch_on_plane(pid)?;
            doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).ok()?;
            let ext = doc.extrude(sk, 3.)?;
            (pid, ext, Some(pid), vec![(0, Locator::Face(fp, fn_))])
        }
    };
    Some(BuiltLater { pick_item, root, plane_id, locators, face_loc, edge_loc, hole2_pt })
}

fn check_place_ok(m: &Mesh, stock: Stock, tk: TargetKind, later: LaterRow, b: &BuiltLater) -> bool {
    match later {
        LaterRow::Fillet | LaterRow::Chamfer => {
            let ep = b.edge_loc.unwrap();
            let bl = blends_of(m);
            bl.len() == 1 && near_pt(bl[0], ep, if tk == TargetKind::RestOfBody { 55. } else { 8. })
        }
        LaterRow::HoleFace => {
            let (fp, _) = b.face_loc.unwrap();
            m.face_at([fp[0], fp[1], fp[2] - 4.], [0., 0., 1.]).is_some()
        }
        LaterRow::HoleTwoEdges => {
            let hpt = b.hole2_pt.unwrap();
            m.face_at([hpt[0], hpt[1], hpt[2] - 4.], [0., 0., 1.]).is_some()
        }
        LaterRow::SketchFaceExtrude => {
            let (fp, _) = b.face_loc.unwrap();
            m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some()
        }
        LaterRow::SketchFollowsEdge => {
            let (fp, _) = b.face_loc.unwrap();
            m.face_at([fp[0] + 1., fp[1] + 1., fp[2] + 3.], [0., 0., 1.]).is_some()
                || m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some()
                || m.exact_bounds.is_some_and(|[_, hi]| hi[2] >= fp[2] + 2.9)
        }
        LaterRow::ShellOpen => {
            let (fp, _) = b.face_loc.unwrap();
            m.face_at([fp[0], fp[1], 1.], [0., 0., 1.]).is_some()
        }
        LaterRow::UpToFace => {
            let (fp, _) = b.face_loc.unwrap();
            let r = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 0.75 } else { 1.5 };
            m.face_at([fp[0] + r, fp[1], fp[2] - 2.], [-1., 0., 0.]).is_some()
        }
        LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish => {
            let (fp, _) = b.face_loc.unwrap();
            m.exact_bounds.is_some_and(|[lo, hi]| near(lo[2], fp[2] + 5., 1e-4) && near(hi[2], fp[2] + 8., 1e-4))
        }
    }
}

/// Table 2 (`toggle_rule.tsv`) & Table 5 (`toggle_roundtrip.tsv`)
#[test]
fn probe_table2_and_5_rule_and_roundtrip() {
    let mut engine = MeshEngine::new();
    let mut rule_rows = vec![
        "toggle\tstock\ttarget_kind\tlater_row\trepeat\tinit_whole\tfinal_whole\tinit_keep\tfinal_keep\tbuilt_before\tstrict_ok\tstrict_name_eq_eng\tstrict_doc_eq_fresh\tstrict_vol_ok\tstrict_place_ok\tdelta_ok\tdelta_name_eq_eng\tdelta_doc_eq_fresh\tdelta_vol_ok\tdelta_place_ok\tvol_hand\tvol_delta\tstrict_err\tdelta_err".to_string(),
    ];
    let mut rt_rows = vec![
        "toggle\tstock\ttarget_kind\tlater_row\trepeat\tvariant\tundo_exact_json\tredo_exact_json\treopen_ok\tremove_alone_asks\tremove_alone_ok\tnote".to_string(),
    ];

    let all_laters = [
        LaterRow::Fillet,
        LaterRow::Chamfer,
        LaterRow::HoleFace,
        LaterRow::HoleTwoEdges,
        LaterRow::SketchFaceExtrude,
        LaterRow::SketchFollowsEdge,
        LaterRow::ShellOpen,
        LaterRow::UpToFace,
        LaterRow::PlaneDirect,
        LaterRow::PlaneAboveFinish,
    ];

    // Check current door Undo behavior first (single change, 1 Undo step, no group):
    {
        let mut d = Document::new();
        let (_, boss) = boss_at(&mut d, &mut engine, -20., -15.);
        let p = linear_x(&mut d, boss, 120., 2, false);
        let j0 = d.to_json();
        assert!(d.set_whole_body(p, true));
        assert!(d.undo());
        assert_eq!(d.to_json(), j0, "today set_whole_body is 1 Undo step");
        let m = d.mirror_with_mode(p, Plane3::Yz, 60., true, false).unwrap();
        let j1 = d.to_json();
        assert!(d.set_mirror(m, Plane3::Yz, 60., false));
        assert!(d.undo());
        assert_eq!(d.to_json(), j1, "today set_mirror is 1 Undo step");
    }

    for stock in Stock::ALL {
        for tk in [TargetKind::RepeatedOnly, TargetKind::RestOfBody, TargetKind::BetweenTwo] {
            for later in all_laters {
                if later == LaterRow::ShellOpen && (!matches!(stock, Stock::Boss | Stock::BossInLinear | Stock::BossInMirror | Stock::WholeBody | Stock::WholeInLinear) || tk != TargetKind::RepeatedOnly) {
                    continue;
                }
                if tk == TargetKind::BetweenTwo && matches!(later, LaterRow::HoleFace | LaterRow::SketchFaceExtrude | LaterRow::UpToFace | LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish) {
                    continue;
                }
                for rep in [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror] {
                    // Build toggle sequences applicable to (stock, rep):
                    let mut seqs: Vec<(&str, bool, bool, Vec<(Option<bool>, Option<bool>)>, bool)> = Vec::new();
                    // (name, init_whole, init_keep, steps, wide)
                    if stock.can_feature_repeat() {
                        seqs.push(("whole_off_to_on", false, true, vec![(Some(true), None)], true));
                        seqs.push(("whole_on_to_off", true, true, vec![(Some(false), None)], true));
                        seqs.push(("whole_off_on_off", false, true, vec![(Some(true), None), (Some(false), None)], true));
                        seqs.push(("whole_on_off_on", true, true, vec![(Some(false), None), (Some(true), None)], true));
                    }
                    if rep == Rep::Mirror {
                        let wmodes: &[bool] = if stock.can_feature_repeat() { &[false, true] } else { &[true] };
                        for &w in wmodes {
                            let wide = w && !matches!(stock, Stock::WholeBody | Stock::WholeInLinear);
                            let tag_on_off = if w { "keep_on_to_off_w1" } else { "keep_on_to_off_w0" };
                            let tag_off_on = if w { "keep_off_to_on_w1" } else { "keep_off_to_on_w0" };
                            let tag_on_off_on = if w { "keep_on_off_on_w1" } else { "keep_on_off_on_w0" };
                            let tag_off_on_off = if w { "keep_off_on_off_w1" } else { "keep_off_on_off_w0" };
                            seqs.push((tag_on_off, w, true, vec![(None, Some(false))], wide));
                            seqs.push((tag_off_on, w, false, vec![(None, Some(true))], wide));
                            seqs.push((tag_on_off_on, w, true, vec![(None, Some(false)), (None, Some(true))], wide));
                            seqs.push((tag_off_on_off, w, false, vec![(None, Some(true)), (None, Some(false))], wide));
                        }
                    }

                    for (seq_name, init_whole, init_keep, steps, wide) in seqs {
                        // Skip PlaneDirect on wide=true if later needs a specific non-overlapping setup? No, all build!
                        let mut base_doc = Document::new();
                        let g = make_stock(&mut base_doc, &mut engine, stock);
                        let Some(b) = build_later_on(&mut engine, &mut base_doc, &g, stock, tk, later) else {
                            continue;
                        };
                        // Quick check that pre-insert builds cleanly
                        let (pre_ok, pre_mesh, _, _) = eval_doc(&mut engine, &base_doc, b.root, b.plane_id);
                        if !pre_ok {
                            continue;
                        }
                        let pre_vol = pre_mesh.as_ref().unwrap().volume;
                        let pre_insert_json = base_doc.to_json();

                        let final_whole = steps.iter().rev().find_map(|s| s.0).unwrap_or(init_whole);
                        let final_keep = steps.iter().rev().find_map(|s| s.1).unwrap_or(init_keep);

                        // Fresh doc inserted directly with (final_whole, final_keep)
                        let mut fresh_doc = Document::from_json(&pre_insert_json).unwrap();
                        let fresh_wrapper = fresh_doc
                            .wrap_body(g.body, |d| create_repeat_for_toggle(d, g.body, rep, final_whole, final_keep, wide, stock))
                            .unwrap();
                        let fresh_wmesh = build_exact(&mut engine, &fresh_doc, fresh_wrapper);

                        // Doc inserted with (init_whole, init_keep)
                        let mut doc_init = Document::from_json(&pre_insert_json).unwrap();
                        let wrapper = doc_init
                            .wrap_body(g.body, |d| create_repeat_for_toggle(d, g.body, rep, init_whole, init_keep, wide, stock))
                            .unwrap();
                        let (built_before, _, _, _) = eval_doc(&mut engine, &doc_init, b.root, b.plane_id);
                        let init_json = doc_init.to_json();

                        let vol_hand = hand_volume_after(stock, tk, later, rep, final_whole, final_keep, wide);

                        // Evaluate both variants!
                        let mut res_pair = Vec::new();
                        for variant in [RuleVariant::StrictRe, RuleVariant::DeltaRe] {
                            let mut doc = Document::from_json(&init_json).unwrap();
                            let mut pre_last_toggle_json = String::new();
                            for &(nw, nk) in &steps {
                                let (_, _, failed_now, _) = eval_doc(&mut engine, &doc, b.root, b.plane_id);
                                pre_last_toggle_json = doc.to_json();
                                assert!(toggle_with_rule(&mut doc, wrapper, nw, nk, &failed_now, variant));
                            }
                            let post_json = doc.to_json();
                            let (ok, mesh_opt, _, err) = eval_doc(&mut engine, &doc, b.root, b.plane_id);
                            let vol = mesh_opt.as_ref().map_or(f64::NAN, |m| m.volume);
                            let vol_ok = ok && mesh_opt.as_ref().is_some_and(|m| m.exact && near(m.volume, vol_hand, 3e-2));
                            let place_ok = ok && mesh_opt.as_ref().is_some_and(|m| check_place_ok(m, stock, tk, later, &b));

                            // Compare written picks vs engine's own names on fresh_wmesh
                            let name_eq_eng = b.locators.iter().all(|(slot, loc)| {
                                let Some(written) = doc.item(b.pick_item).unwrap().pick_names.get(*slot).and_then(Option::as_ref) else {
                                    return false;
                                };
                                let Some(eng) = locate_on_mesh(&fresh_wmesh, loc) else {
                                    return false;
                                };
                                picks_equal(written, &eng)
                            });
                            let doc_eq_fresh = doc_picks_equal(&doc, &fresh_doc);

                            // Round-trip (Table 5) on building DeltaRe cells (and StrictRe if different)
                            if ok && variant == RuleVariant::DeltaRe {
                                // Undo last toggle step
                                let undo_ok = doc.undo() && doc.to_json() == pre_last_toggle_json;
                                let redo_ok = doc.redo() && doc.to_json() == post_json;
                                let reopened = Document::from_json(&post_json).unwrap();
                                let (ro_ok, ro_m, _, _) = eval_doc(&mut engine, &reopened, b.root, b.plane_id);
                                let reopen_ok = ro_ok
                                    && ro_m.as_ref().is_some_and(|m| m.exact && near(m.volume, vol_hand, 3e-2) && check_place_ok(m, stock, tk, later, &b));
                                let mut dr = Document::from_json(&post_json).unwrap();
                                let plan = dr.delete_plan(&[wrapper], &HashSet::new()).unwrap();
                                let asks = plan.asks();
                                let rem_ok = if !asks {
                                    dr.delete_unasked(&[wrapper], &HashSet::new()).is_ok()
                                        && {
                                            let (rok, rm, _, _) = eval_doc(&mut engine, &dr, b.root, b.plane_id);
                                            rok && rm.as_ref().is_some_and(|m| near(m.volume, pre_vol, 3e-2) && check_place_ok(m, stock, tk, later, &b))
                                        }
                                } else {
                                    false
                                };
                                rt_rows.push(format!(
                                    "{seq_name}\t{stock:?}\t{tk:?}\t{later:?}\t{rep:?}\tDeltaRe\t{undo_ok}\t{redo_ok}\t{reopen_ok}\t{asks}\t{rem_ok}\t"
                                ));
                            }
                            res_pair.push((ok, name_eq_eng, doc_eq_fresh, vol_ok, place_ok, vol, err));
                        }
                        let (s_ok, s_eng, s_fresh, s_vok, s_pok, _, s_err) = &res_pair[0];
                        let (d_ok, d_eng, d_fresh, d_vok, d_pok, d_vol, d_err) = &res_pair[1];
                        rule_rows.push(format!(
                            "{seq_name}\t{stock:?}\t{tk:?}\t{later:?}\t{rep:?}\t{init_whole}\t{final_whole}\t{init_keep}\t{final_keep}\t{built_before}\t{s_ok}\t{s_eng}\t{s_fresh}\t{s_vok}\t{s_pok}\t{d_ok}\t{d_eng}\t{d_fresh}\t{d_vok}\t{d_pok}\t{vol_hand:.3}\t{d_vol:.3}\t{s_err}\t{d_err}"
                        ));
                    }
                }
            }
        }
    }

    std::fs::write(out_dir().join("toggle_rule.tsv"), rule_rows.join("\n") + "\n").unwrap();
    std::fs::write(out_dir().join("toggle_roundtrip.tsv"), rt_rows.join("\n") + "\n").unwrap();
    eprintln!("Table 2 rows={}, Table 5 rows={}", rule_rows.len() - 1, rt_rows.len() - 1);
}

/// Table 3 (`toggle_made_after.tsv`): picks made AFTER the repeat was put in.
#[test]
fn probe_table3_made_after() {
    let mut engine = MeshEngine::new();
    let mut rows = vec![
        "scenario\trepeat\tinit_whole\tinit_keep\ttoggle\tlater_row\tvariant\tbuilt_before\tbuilt_after\tlanded_where\tcopy_moved_to_orig\tpick_before\tpick_after\tvol_before\tvol_after\terror".to_string(),
    ];

    let laters = ["Chamfer", "Fillet", "HoleFace", "SketchFaceExtrude", "UpToFace", "PlaneDirect"];
    // Build Boss, insert repeat FIRST, then pick on RestOfBody / Original / Copy / BetweenOrigPlate / BetweenCopyPlate.
    for rep in [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror] {
        // Use wide=true for whole_body toggles on Boss (copies are at +120 in X / rotated 90 deg around [0,-200,0] / mirrored across x=60)
        // AND also wide=false for Mirror keep toggles in feature mode (copy inside plate at [-20, +15])
        let configs: Vec<(&str, bool, bool, Option<bool>, Option<bool>, bool)> = if rep == Rep::Mirror {
            vec![
                ("whole_off_to_on", false, true, Some(true), None, true),
                ("whole_on_to_off", true, true, Some(false), None, true),
                ("keep_on_to_off_w0", false, true, None, Some(false), false),
                ("keep_off_to_on_w0", false, false, None, Some(true), false),
                ("keep_on_to_off_w1", true, true, None, Some(false), true),
                ("keep_off_to_on_w1", true, false, None, Some(true), true),
            ]
        } else {
            vec![
                ("whole_off_to_on", false, true, Some(true), None, true),
                ("whole_on_to_off", true, true, Some(false), None, true),
            ]
        };

        for (tname, init_whole, init_keep, nw, nk, wide) in configs {
            let copy_center = match (rep, wide) {
                (Rep::Linear1D | Rep::Linear2D, true) => [100., -15., 20.],
                (Rep::Circular, true) => [-185., -220., 20.], // rot +90 about [0,-200]: (dx=-20,dy=185) -> (-185,-20) + (0,-200) = (-185,-220)
                (Rep::Mirror, true) => [140., -15., 20.],      // mirror across x=60: 120 - (-20) = 140
                (Rep::Mirror, false) => [-20., 15., 20.],      // mirror across y=0: (-20, +15)
                _ => unreachable!(),
            };
            let copy_edge_top = match (rep, wide) {
                (Rep::Linear1D | Rep::Linear2D, true) => [105., -15., 20.],
                (Rep::Circular, true) => [-185., -215., 20.],
                (Rep::Mirror, true) => [135., -15., 20.],
                (Rep::Mirror, false) => [-15., 15., 20.],
                _ => unreachable!(),
            };
            let copy_edge_base = match (rep, wide) {
                (Rep::Linear1D | Rep::Linear2D, true) => [105., -15., 10.],
                (Rep::Circular, true) => [-185., -215., 10.],
                (Rep::Mirror, true) => [135., -15., 10.],
                (Rep::Mirror, false) => [-15., 15., 10.],
                _ => unreachable!(),
            };

            let scenarios: &[(&str, P3, P3, bool)] = if !init_keep {
                // While keep=false, only MirroredCopy (and RestOfBody if whole=false) exist!
                if init_whole {
                    &[("Copy", copy_center, copy_edge_top, true)]
                } else {
                    &[
                        ("RestOfBody", [35., 35., 10.], [50., 0., 10.], false),
                        ("Copy", copy_center, copy_edge_top, true),
                        ("BetweenCopyPlate", [35., 35., 10.], copy_edge_base, true),
                    ]
                }
            } else if init_whole {
                &[
                    ("RestOfBody", [35., 35., 10.], [50., 0., 10.], false),
                    ("Original", [-20., -15., 20.], [-15., -15., 20.], false),
                    ("Copy", copy_center, copy_edge_top, true),
                    ("BetweenOrigPlate", [35., 35., 10.], [-15., -15., 10.], false),
                    ("BetweenCopyPlate", [35., 35., 10.], copy_edge_base, true),
                ]
            } else {
                &[
                    ("RestOfBody", [35., 35., 10.], [50., 0., 10.], false),
                    ("Original", [-20., -15., 20.], [-15., -15., 20.], false),
                    ("Copy", copy_center, copy_edge_top, true),
                    ("BetweenOrigPlate", [35., 35., 10.], [-15., -15., 10.], false),
                    // Note: in wide=true feature mode, copy boss is off-plate so BetweenCopyPlate only exists for wide=false!
                ]
            };

            for &(scen, fp, ep, is_copy) in scenarios {
                if scen.starts_with("Between") && !matches!(ep[2] as i32, 10) {
                    continue;
                }
                for &later in &laters {
                    if scen.starts_with("Between") && !matches!(later, "Chamfer" | "Fillet") {
                        continue;
                    }
                    let mut doc0 = Document::new();
                    let (_, boss) = boss_at(&mut doc0, &mut engine, -20., -15.);
                    let wrapper = create_repeat_for_toggle(&mut doc0, boss, rep, init_whole, init_keep, wide, Stock::Boss).unwrap();
                    let mw = build_exact(&mut engine, &doc0, wrapper);

                    // Build later row directly on `wrapper` (AFTER repeat exists)
                    let (pick_item, root, plane_id): (ItemId, ItemId, Option<ItemId>) = match later {
                        "Chamfer" | "Fillet" => {
                            let Some(e) = mw.edge_at(ep) else { continue };
                            let Some(n) = mw.edge_name_at(e as usize, ep) else { continue };
                            let id = if later == "Chamfer" {
                                doc0.chamfer(wrapper, 0.5, vec![ep]).unwrap()
                            } else {
                                doc0.fillet(wrapper, 0.5, vec![ep]).unwrap()
                            };
                            doc0.set_pick_names(id, vec![Some(n)]);
                            (id, id, None)
                        }
                        "HoleFace" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some(n) = mw.face_name(f as usize).cloned() else { continue };
                            let at = FacePick { point: fp, normal: [0., 0., 1.] };
                            let (at, n) = mw.anchored_hole_entry(&n, at).unwrap_or((at, n));
                            let id = doc0.hole(wrapper, 3., Some(4.), at).unwrap();
                            doc0.set_pick_names(id, vec![Some(n)]);
                            (id, id, None)
                        }
                        "SketchFaceExtrude" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some((n, grid, plane)) = mw.sketch_support(f as usize) else { continue };
                            let Ok(fr) = mw.resolve_sketch_plane(&n, &grid, plane) else { continue };
                            let sk = doc0.add_sketch(plane);
                            doc0.attach_sketch(sk, wrapper, n, grid, plane, (fr.position, fr.rotation)).unwrap();
                            doc0.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).unwrap();
                            let (u, _) = doc0.extrude_on_body(CombineMode::Union, wrapper, sk, 3.).unwrap();
                            (sk, u, None)
                        }
                        "UpToFace" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some(n) = mw.face_name(f as usize).cloned() else { continue };
                            let sk = doc0.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
                            doc0.try_sketch_add(sk, Outline::Circle { center: [fp[0], fp[1]], radius: 1.5 }).unwrap();
                            let (cut, _) = doc0.extrude_on_body(CombineMode::Cut, wrapper, sk, 5.).unwrap();
                            doc0.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).unwrap();
                            (cut, cut, None)
                        }
                        "PlaneDirect" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some((n, grid, plane)) = mw.sketch_support(f as usize) else { continue };
                            let pid = doc0.add_reference_plane(
                                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: wrapper, grid, plane }), offset: 5. },
                                vec![n],
                            ).unwrap();
                            let sk = doc0.add_sketch_on_plane(pid).unwrap();
                            doc0.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
                            let ext = doc0.extrude(sk, 3.).unwrap();
                            (pid, ext, Some(pid))
                        }
                        _ => unreachable!(),
                    };

                    let (b_ok, b_m, b_failed, _) = eval_doc(&mut engine, &doc0, root, plane_id);
                    if !b_ok {
                        continue;
                    }
                    let b_vol = b_m.as_ref().unwrap().volume;
                    let pick_before = doc0.item(pick_item).unwrap().pick_names[0].as_ref().map(fmt_pick).unwrap_or_default();
                    let json0 = doc0.to_json();

                    for variant in [RuleVariant::StrictRe, RuleVariant::DeltaRe] {
                        let mut doc = Document::from_json(&json0).unwrap();
                        assert!(toggle_with_rule(&mut doc, wrapper, nw, nk, &b_failed, variant));
                        let (a_ok, a_m, _, a_err) = eval_doc(&mut engine, &doc, root, plane_id);
                        let a_vol = a_m.as_ref().map_or(f64::NAN, |m| m.volume);
                        let pick_after = doc.item(pick_item).unwrap().pick_names[0].as_ref().map(fmt_pick).unwrap_or_default();

                        // Determine where feature landed!
                        let landed = if !a_ok {
                            "failed"
                        } else {
                            let m = a_m.as_ref().unwrap();
                            match later {
                                "Chamfer" | "Fillet" => {
                                    let bl = blends_of(m);
                                    if bl.len() != 1 {
                                        "wrong_count"
                                    } else if near_pt(bl[0], ep, if scen == "RestOfBody" { 55. } else { 8. }) {
                                        if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" }
                                    } else if near_pt(bl[0], [-15., -15., 20.], 8.) || near_pt(bl[0], [-15., -15., 10.], 8.) {
                                        "original"
                                    } else {
                                        "other"
                                    }
                                }
                                "HoleFace" => {
                                    if m.face_at([fp[0], fp[1], fp[2] - 4.], [0., 0., 1.]).is_some() {
                                        if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" }
                                    } else if m.face_at([-20., -15., 16.], [0., 0., 1.]).is_some() {
                                        "original"
                                    } else {
                                        "other"
                                    }
                                }
                                "SketchFaceExtrude" => {
                                    if m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some() {
                                        if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" }
                                    } else if m.face_at([-20., -15., 23.], [0., 0., 1.]).is_some() {
                                        "original"
                                    } else {
                                        "other"
                                    }
                                }
                                "UpToFace" => {
                                    if m.face_at([fp[0] + 1.5, fp[1], fp[2] - 2.], [-1., 0., 0.]).is_some() {
                                        if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" }
                                    } else if m.face_at([-18.5, -15., 18.], [-1., 0., 0.]).is_some() {
                                        "original"
                                    } else {
                                        "other"
                                    }
                                }
                                "PlaneDirect" => {
                                    // Plane on face stays at z = fp[2] + 5; check pick_after has copy slot if is_copy
                                    if is_copy {
                                        if pick_has_copy_of(doc.item(pick_item).unwrap().pick_names[0].as_ref().unwrap(), wrapper) { "copy" } else { "original" }
                                    } else if scen == "RestOfBody" { "plate" } else { "original" }
                                }
                                _ => "other",
                            }
                        };
                        let copy_moved = is_copy && landed == "original";
                        rows.push(format!(
                            "{scen}\t{rep:?}\t{init_whole}\t{init_keep}\t{tname}\t{later}\t{variant:?}\t{b_ok}\t{a_ok}\t{landed}\t{copy_moved}\t{pick_before}\t{pick_after}\t{b_vol:.3}\t{a_vol:.3}\t{a_err}"
                        ));
                    }
                }
            }
        }
    }
    std::fs::write(out_dir().join("toggle_made_after.tsv"), rows.join("\n") + "\n").unwrap();
    eprintln!("Table 3 rows={}", rows.len() - 1);
}

/// Table 4 (`toggle_keep_off.tsv`): What the engine names mirrored faces/edges when `keep=false`,
/// and whether a pick made on the copy while `keep=false` is ALWAYS distinguishable from a pick
/// made on the original before a `keep=false` insert.
#[test]
fn probe_table4_keep_off() {
    let mut engine = MeshEngine::new();
    let mut rows = vec![
        "stock\twhole_body\tplane_mode\tkind\tpre_insert_orig_pick\tkeep_off_copy_pick\tcopy_has_inst1\tdistinguishable\tcopy_survives_keep_on\tcopy_stays_on_copy\tkeep_on_err".to_string(),
    ];

    for stock in [Stock::Boss, Stock::Pocket, Stock::Hole, Stock::Rib, Stock::WholeBody] {
        let wmodes: &[bool] = if stock.can_feature_repeat() { &[false, true] } else { &[true] };
        for &whole_body in wmodes {
            // Test both disjoint mirror (Xz@0 for whole=false, Yz@60 for whole=true) AND cutting mirror (Yz@-17 for Boss/WholeBody)
            let planes: Vec<(&str, Plane3, f64)> = match (stock, whole_body) {
                (Stock::Boss, false) => vec![("disjoint_xz0", Plane3::Xz, 0.), ("cutting_yz_m17", Plane3::Yz, -17.)],
                (Stock::Boss, true) => vec![("disjoint_yz60", Plane3::Yz, 60.), ("cutting_yz_m17", Plane3::Yz, -17.)],
                (Stock::WholeBody, true) => vec![("disjoint_xz0", Plane3::Xz, 0.), ("cutting_yz_m17", Plane3::Yz, -17.)],
                (_, false) => vec![("disjoint_xz0", Plane3::Xz, 0.)],
                (_, true) => vec![("disjoint_yz60", Plane3::Yz, 60.)],
            };
            for (pmode, plane, off) in planes {
                let mut doc = Document::new();
                let g = make_stock(&mut doc, &mut engine, stock);
                let m_orig = build_exact(&mut engine, &doc, g.body);

                let reflect = |p: P3| -> P3 {
                    match plane {
                        Plane3::Yz => [2. * off - p[0], p[1], p[2]],
                        Plane3::Xz => [p[0], 2. * off - p[1], p[2]],
                        Plane3::Xy => [p[0], p[1], 2. * off - p[2]],
                    }
                };

                // Pre-insert original face & edge picks
                let orig_face_pick = m_orig
                    .face_at(g.rep_face.0, g.rep_face.1)
                    .and_then(|f| m_orig.face_name(f as usize).cloned());
                let orig_edge_pick = m_orig
                    .edge_at(g.rep_edge)
                    .and_then(|e| m_orig.edge_name_at(e as usize, g.rep_edge));

                let mirror = doc.mirror_with_mode(g.body, plane, off, false, whole_body).unwrap();
                let m_koff = build_exact(&mut engine, &doc, mirror);

                // Copy face pick & copy edge pick on Mirror{keep:false}
                let copy_fp = reflect(g.rep_face.0);
                let copy_ep = reflect(g.rep_edge);
                let copy_face_pick = m_koff
                    .face_at(copy_fp, g.rep_face.1)
                    .and_then(|f| m_koff.face_name(f as usize).cloned());
                let copy_edge_pick = m_koff
                    .edge_at(copy_ep)
                    .and_then(|e| m_koff.edge_name_at(e as usize, copy_ep));

                // Check Face (HoleFace on copy) and Edge (Chamfer on copy), then toggle keep: false -> true (NO rewrite!)
                for (kind, pre_p, copy_p, is_face) in [
                    ("MirroredFace", orig_face_pick, copy_face_pick, true),
                    ("MirroredEdge", orig_edge_pick, copy_edge_pick, false),
                ] {
                    let pre_s = pre_p.as_ref().map(fmt_pick).unwrap_or_else(|| "NONE".into());
                    let copy_s = copy_p.as_ref().map(fmt_pick).unwrap_or_else(|| "NONE".into());
                    let has_i1 = copy_p.as_ref().is_some_and(|p| pick_has_copy_of(p, mirror));
                    let dist = pre_p.as_ref().zip(copy_p.as_ref()).is_some_and(|(a, b)| !picks_equal(a, b) && has_i1);

                    // Build a real feature on the copy while keep=false, then flip keep: false -> true with NO rewrite!
                    let (survives, stays_copy, kerr) = if let Some(cp) = copy_p {
                        let mut d2 = Document::from_json(&doc.to_json()).unwrap();
                        let root = if is_face {
                            let at = FacePick { point: copy_fp, normal: g.rep_face.1 };
                            let (at, cp2) = m_koff.anchored_hole_entry(&cp, at).unwrap_or((at, cp));
                            let dia = if matches!(stock, Stock::Rib) { 1.5 } else { 3. };
                            let h = d2.hole(mirror, dia, Some(4.), at).unwrap();
                            d2.set_pick_names(h, vec![Some(cp2)]);
                            h
                        } else {
                            let sz = if matches!(stock, Stock::Rib) { 0.5 } else { 1.0 };
                            let ch = d2.chamfer(mirror, sz, vec![copy_ep]).unwrap();
                            d2.set_pick_names(ch, vec![Some(cp)]);
                            ch
                        };
                        let (ok0, _, _, _) = eval_doc(&mut engine, &d2, root, None);
                        assert!(ok0, "copy feature on keep=false must build before toggle: {stock:?}/{whole_body}/{pmode}/{kind}");
                        assert!(d2.set_mirror(mirror, plane, off, true));
                        let (ok1, m1, _, err1) = eval_doc(&mut engine, &d2, root, None);
                        let on_copy = if ok1 {
                            let mm = m1.as_ref().unwrap();
                            if is_face {
                                mm.face_at([copy_fp[0], copy_fp[1], copy_fp[2] - 4.], [0., 0., 1.]).is_some()
                                    && mm.face_at([g.rep_face.0[0], g.rep_face.0[1], g.rep_face.0[2] - 4.], [0., 0., 1.]).is_none()
                            } else {
                                let bl = blends_of(mm);
                                // On cutting_yz_m17, top face merges so chamfer bevel may have face_names=None or be near copy_ep
                                bl.iter().any(|&p| near_pt(p, copy_ep, 8.))
                                    || mm.face_at([copy_ep[0], copy_ep[1], copy_ep[2] - 0.5], [0., 0., 1.]).is_none()
                            }
                        } else {
                            false
                        };
                        (ok1, on_copy, err1)
                    } else {
                        (false, false, "no pick".into())
                    };
                    rows.push(format!(
                        "{stock:?}\t{whole_body}\t{pmode}\t{kind}\t{pre_s}\t{copy_s}\t{has_i1}\t{dist}\t{survives}\t{stays_copy}\t{kerr}"
                    ));
                }

                // Also check RestOfBody when whole_body=false (must be unmarked and distinguishable from MirroredCopy!)
                if !whole_body {
                    if let Some((rfp, rfn)) = g.rest_face {
                        let pre_rest = m_orig.face_at(rfp, rfn).and_then(|f| m_orig.face_name(f as usize).cloned());
                        let koff_rest = m_koff.face_at(rfp, rfn).and_then(|f| m_koff.face_name(f as usize).cloned());
                        let has_i1 = koff_rest.as_ref().is_some_and(|p| pick_has_copy_of(p, mirror));
                        rows.push(format!(
                            "{stock:?}\t{whole_body}\t{pmode}\tRestOfBodyFace\t{}\t{}\t{has_i1}\tn/a_unrepeated\ttrue\tn/a\t",
                            pre_rest.as_ref().map(fmt_pick).unwrap_or_default(),
                            koff_rest.as_ref().map(fmt_pick).unwrap_or_default(),
                        ));
                    }
                }
            }
        }
    }
    std::fs::write(out_dir().join("toggle_keep_off.tsv"), rows.join("\n") + "\n").unwrap();
    eprintln!("Table 4 rows={}", rows.len() - 1);
}

/// Table 6 (`toggle_nested_merged.tsv`):
/// - Table C's two chains (Mirror of Pattern, Pattern of Mirror) with toggles on inner and outer;
/// - All 45 merged cells (42 common_surface + 2 half-merged + 1 overlapping parallel hole) with toggles.
#[test]
fn probe_table6_nested_and_merged() {
    let mut engine = MeshEngine::new();
    let mut rows = vec![
        "group\tcase\tpick_or_later\ttoggle\tbefore_ok\traw_after_ok\tstrict_after_ok\tdelta_after_ok\tvol_hand\tvol_delta\tplace_ok\traw_err\tdelta_err".to_string(),
    ];

    // Part A: Nested chains (Mirror of Pattern & Pattern of Mirror), picks a/b/c/d + r (plate)
    for mirror_outer in [true, false] {
        let chain_name = if mirror_outer { "mirror_of_pattern" } else { "pattern_of_mirror" };
        // Use wide=true spacings? No, in feature mode keep bosses inside plate, wait:
        // If we toggle whole_body on inner or outer, use spacing=120 / Mirror Yz@60 so BOTH feature and whole are disjoint!
        // Let's test BOTH:
        // - `wide=true` (for whole_body toggles on inner & outer, AND keep toggles)
        // - `wide=false` (exact Table C coordinates: boss at [-20,-15], Pattern +X 30, Mirror Xz@0, for keep toggles!)
        for wide in [true, false] {
            let step = if wide { 120. } else { 30. };
            let (mplane, moff) = if wide { (Plane3::Yz, 60.) } else { (Plane3::Xz, 0.) };
            let mut base = Document::new();
            let (_, boss) = boss_at(&mut base, &mut engine, -20., -15.);
            let (inner, outer) = if mirror_outer {
                let p = linear_x(&mut base, boss, step, 2, false);
                let m = base.mirror_with_mode(p, mplane, moff, true, false).unwrap();
                (p, m)
            } else {
                let m = base.mirror_with_mode(boss, mplane, moff, true, false).unwrap();
                let p = linear_x(&mut base, m, step, 2, false);
                (m, p)
            };
            // Edge points for a (orig), b (inner copy), c (outer copy of orig), d (outer copy of inner), r (plate)
            let reflect = |p: P3| -> P3 {
                match mplane {
                    Plane3::Yz => [2. * moff - p[0], p[1], p[2]],
                    Plane3::Xz => [p[0], 2. * moff - p[1], p[2]],
                    Plane3::Xy => [p[0], p[1], 2. * moff - p[2]],
                }
            };
            let shift = |p: P3| -> P3 { [p[0] + step, p[1], p[2]] };
            let ep_a = [-15., -15., 20.];
            let (ep_b, ep_c, ep_d) = if mirror_outer {
                (shift(ep_a), reflect(ep_a), reflect(shift(ep_a)))
            } else {
                (reflect(ep_a), shift(ep_a), shift(reflect(ep_a)))
            };
            let ep_r = [50., 0., 10.];

            let toggles: Vec<(&str, ItemId, Option<bool>, Option<bool>, bool)> = if wide {
                let mirror_id = if mirror_outer { outer } else { inner };
                let mirror_tag = if mirror_outer { "outer" } else { "inner" };
                vec![
                    ("inner_whole_off_to_on", inner, Some(true), None, false),
                    ("outer_whole_off_to_on", outer, Some(true), None, false),
                    ("inner_whole_on_to_off", inner, Some(false), None, true),
                    ("outer_whole_on_to_off", outer, Some(false), None, true),
                    (if mirror_outer { "outer_keep_on_to_off" } else { "inner_keep_on_to_off" }, mirror_id, None, Some(false), false),
                    (if mirror_outer { "outer_keep_on_off_on" } else { "inner_keep_on_off_on" }, mirror_id, None, Some(true), false),
                ]
                .into_iter()
                .map(|x| { let _ = mirror_tag; x })
                .collect()
            } else {
                let mirror_id = if mirror_outer { outer } else { inner };
                vec![
                    (if mirror_outer { "outer_keep_on_to_off_tableC" } else { "inner_keep_on_to_off_tableC" }, mirror_id, None, Some(false), false),
                    (if mirror_outer { "outer_keep_on_off_on_tableC" } else { "inner_keep_on_off_on_tableC" }, mirror_id, None, Some(true), false),
                ]
            };

            for (tname, target_rep, nw, nk, start_whole_true) in toggles {
                // Build doc with initial whole setting if start_whole_true.
                // Note: if inner starts whole=true, outer must also be whole=true (a whole-body
                // repeat cannot be repeated as a feature).
                let mut doc0 = Document::from_json(&base.to_json()).unwrap();
                if start_whole_true {
                    if target_rep == inner {
                        assert!(doc0.set_whole_body(outer, true));
                    }
                    assert!(doc0.set_whole_body(target_rep, true));
                }
                let (m0_ok, m0_opt, _, _) = eval_doc(&mut engine, &doc0, outer, None);
                if !m0_ok {
                    continue;
                }
                let m0 = m0_opt.unwrap();
                for &(plabel, ep) in &[("a_orig", ep_a), ("b_inner_copy", ep_b), ("c_outer_copy", ep_c), ("d_both_copy", ep_d), ("r_plate", ep_r)] {
                    let Some(eidx) = m0.edge_at(ep) else { continue };
                    let Some(ename) = m0.edge_name_at(eidx as usize, ep) else { continue };
                    let mut doc = Document::from_json(&doc0.to_json()).unwrap();
                    let ch = doc.chamfer(outer, 0.5, vec![ep]).unwrap();
                    doc.set_pick_names(ch, vec![Some(ename)]);
                    let (b_ok, _, b_failed, _) = eval_doc(&mut engine, &doc, ch, None);
                    if !b_ok {
                        continue;
                    }
                    let json0 = doc.to_json();
                    let is_roundtrip_keep = tname.contains("on_off_on");

                    // Raw toggle (no rule)
                    let mut d_raw = Document::from_json(&json0).unwrap();
                    if is_roundtrip_keep {
                        assert!(d_raw.set_mirror(target_rep, mplane, moff, false));
                        assert!(d_raw.set_mirror(target_rep, mplane, moff, true));
                    } else if let Some(w) = nw {
                        assert!(d_raw.set_whole_body(target_rep, w));
                    } else if let Some(k) = nk {
                        assert!(d_raw.set_mirror(target_rep, mplane, moff, k));
                    }
                    let (raw_ok, _, _, raw_err) = eval_doc(&mut engine, &d_raw, ch, None);

                    // StrictRe
                    let mut d_s = Document::from_json(&json0).unwrap();
                    if is_roundtrip_keep {
                        assert!(toggle_with_rule(&mut d_s, target_rep, None, Some(false), &b_failed, RuleVariant::StrictRe));
                        let (_, _, f_mid, _) = eval_doc(&mut engine, &d_s, ch, None);
                        assert!(toggle_with_rule(&mut d_s, target_rep, None, Some(true), &f_mid, RuleVariant::StrictRe));
                    } else {
                        assert!(toggle_with_rule(&mut d_s, target_rep, nw, nk, &b_failed, RuleVariant::StrictRe));
                    }
                    let (s_ok, _, _, _) = eval_doc(&mut engine, &d_s, ch, None);

                    // DeltaRe
                    let mut d_d = Document::from_json(&json0).unwrap();
                    if is_roundtrip_keep {
                        assert!(toggle_with_rule(&mut d_d, target_rep, None, Some(false), &b_failed, RuleVariant::DeltaRe));
                        let (_, _, f_mid, _) = eval_doc(&mut engine, &d_d, ch, None);
                        assert!(toggle_with_rule(&mut d_d, target_rep, None, Some(true), &f_mid, RuleVariant::DeltaRe));
                    } else {
                        assert!(toggle_with_rule(&mut d_d, target_rep, nw, nk, &b_failed, RuleVariant::DeltaRe));
                    }
                    let (d_ok, d_m, _, d_err) = eval_doc(&mut engine, &d_d, ch, None);
                    let d_vol = d_m.as_ref().map_or(f64::NAN, |m| m.volume);
                    let place_ok = d_ok && d_m.as_ref().is_some_and(|m| {
                        let bl = blends_of(m);
                        bl.len() == 1 && near_pt(bl[0], ep, if plabel == "r_plate" { 55. } else { 8. })
                    });
                    rows.push(format!(
                        "nested\t{chain_name}/wide={wide}\t{plabel}\t{tname}\t{b_ok}\t{raw_ok}\t{s_ok}\t{d_ok}\tn/a\t{d_vol:.3}\t{place_ok}\t{raw_err}\t{d_err}"
                    ));
                }
            }
        }
    }

    // Part B: All 45 merged cells (42 common_surface + 2 half-merged + 1 overlapping parallel hole)
    for (label, whole_stock, mirror_cut, init_whole) in [
        ("boss_mirror_cut_feat", false, true, false),
        ("boss_mirror_cut_whole", false, true, true),
        ("boss_touching_lin_feat", false, false, false),
        ("boss_touching_lin_whole", false, false, true),
        ("whole_mirror_cut", true, true, true),
        ("whole_touching_lin", true, false, true),
    ] {
        let fp = if whole_stock { [-24., -15., 20.] } else { [-22., -15., 20.] };
        let ep = if whole_stock { [-24., -23., 20.] } else { [-22., -20., 20.] };
        let front_y = ep[1];

        for later in ["Chamfer", "Fillet", "HoleFace", "SketchFaceExtrude", "ShellOpen", "UpToFace", "PlaneAboveFinish"] {
            let mut toggles: Vec<(&str, Option<bool>, Option<bool>, bool)> = Vec::new();
            if !whole_stock {
                toggles.push((if init_whole { "whole_on_to_off" } else { "whole_off_to_on" }, Some(!init_whole), None, false));
            }
            if mirror_cut {
                toggles.push(("keep_on_to_off", None, Some(false), false));
                toggles.push(("keep_on_off_on", None, Some(true), true));
            }
            for (tname, nw, nk, rt_keep) in toggles {
                let mut doc = Document::new();
                let body = if whole_stock {
                    let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
                    doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
                    doc.extrude(s, 20.).unwrap()
                } else {
                    boss_at(&mut doc, &mut engine, -20., -15.).1
                };
                let m0 = build_exact(&mut engine, &doc, body);
                let (root, plane_id): (ItemId, Option<ItemId>) = match later {
                    "Chamfer" => (chamfer_at(&mut engine, &mut doc, body, 1.0, ep), None),
                    "Fillet" => (fillet_at(&mut engine, &mut doc, body, 1.0, ep), None),
                    "HoleFace" => {
                        let at = FacePick { point: fp, normal: [0., 0., 1.] };
                        let f = m0.face_at(at.point, at.normal).unwrap() as usize;
                        let n = m0.face_name(f).unwrap().clone();
                        let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
                        let h = doc.hole(body, 3., Some(4.), at).unwrap();
                        doc.set_pick_names(h, vec![Some(n)]);
                        (h, None)
                    }
                    "SketchFaceExtrude" => {
                        let f = m0.face_at(fp, [0., 0., 1.]).unwrap() as usize;
                        let (n, grid, plane) = m0.sketch_support(f).unwrap();
                        let fr = m0.resolve_sketch_plane(&n, &grid, plane).unwrap();
                        let sk = doc.add_sketch(plane);
                        doc.attach_sketch(sk, body, n, grid, plane, (fr.position, fr.rotation)).unwrap();
                        doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).unwrap();
                        (doc.extrude_on_body(CombineMode::Union, body, sk, 3.).unwrap().0, None)
                    }
                    "ShellOpen" => {
                        let at = FacePick { point: fp, normal: [0., 0., 1.] };
                        let f = m0.face_at(at.point, at.normal).unwrap() as usize;
                        let n = m0.face_name(f).unwrap().clone();
                        let sh = doc.shell(body, 1.0, Some(at)).unwrap();
                        doc.set_pick_names(sh, vec![Some(n)]);
                        (sh, None)
                    }
                    "UpToFace" => {
                        let f = m0.face_at(fp, [0., 0., 1.]).unwrap() as usize;
                        let n = m0.face_name(f).unwrap().clone();
                        let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
                        doc.try_sketch_add(sk, Outline::Circle { center: [fp[0], fp[1]], radius: 1.5 }).unwrap();
                        let (cut, _) = doc.extrude_on_body(CombineMode::Cut, body, sk, 5.).unwrap();
                        doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).unwrap();
                        (cut, None)
                    }
                    "PlaneAboveFinish" => {
                        let far_ep = if whole_stock { [-28., -15., 20.] } else if mirror_cut { [50., 0., 10.] } else { [-50., 0., 10.] };
                        let ch = chamfer_at(&mut engine, &mut doc, body, 0.5, far_ep);
                        let m2 = build_exact(&mut engine, &doc, ch);
                        let f = m2.face_at(fp, [0., 0., 1.]).unwrap() as usize;
                        let (n, grid, plane) = m2.sketch_support(f).unwrap();
                        let pid = doc.add_reference_plane(
                            ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: ch, grid, plane }), offset: 5. },
                            vec![n],
                        ).unwrap();
                        let sk = doc.add_sketch_on_plane(pid).unwrap();
                        doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
                        (doc.extrude(sk, 3.).unwrap(), Some(pid))
                    }
                    _ => unreachable!(),
                };
                let wrapper = doc.wrap_body(body, |d| {
                    if mirror_cut {
                        d.mirror_with_mode(body, Plane3::Yz, -17., true, init_whole)
                    } else {
                        Some(linear_x(d, body, if whole_stock { 16. } else { 10. }, 2, init_whole))
                    }
                }).unwrap();
                let (b_ok, _, b_failed, _) = eval_doc(&mut engine, &doc, root, plane_id);
                let json0 = doc.to_json();

                let mut d_raw = Document::from_json(&json0).unwrap();
                if rt_keep {
                    assert!(d_raw.set_mirror(wrapper, Plane3::Yz, -17., false));
                    assert!(d_raw.set_mirror(wrapper, Plane3::Yz, -17., true));
                } else if let Some(w) = nw {
                    assert!(d_raw.set_whole_body(wrapper, w));
                } else if let Some(k) = nk {
                    assert!(d_raw.set_mirror(wrapper, Plane3::Yz, -17., k));
                }
                let (raw_ok, _, _, raw_err) = eval_doc(&mut engine, &d_raw, root, plane_id);

                let mut d_s = Document::from_json(&json0).unwrap();
                if rt_keep {
                    assert!(toggle_with_rule(&mut d_s, wrapper, None, Some(false), &b_failed, RuleVariant::StrictRe));
                    let (_, _, f_mid, _) = eval_doc(&mut engine, &d_s, root, plane_id);
                    assert!(toggle_with_rule(&mut d_s, wrapper, None, Some(true), &f_mid, RuleVariant::StrictRe));
                } else {
                    assert!(toggle_with_rule(&mut d_s, wrapper, nw, nk, &b_failed, RuleVariant::StrictRe));
                }
                let (s_ok, _, _, _) = eval_doc(&mut engine, &d_s, root, plane_id);

                let mut d_d = Document::from_json(&json0).unwrap();
                if rt_keep {
                    assert!(toggle_with_rule(&mut d_d, wrapper, None, Some(false), &b_failed, RuleVariant::DeltaRe));
                    let (_, _, f_mid, _) = eval_doc(&mut engine, &d_d, root, plane_id);
                    assert!(toggle_with_rule(&mut d_d, wrapper, None, Some(true), &f_mid, RuleVariant::DeltaRe));
                } else {
                    assert!(toggle_with_rule(&mut d_d, wrapper, nw, nk, &b_failed, RuleVariant::DeltaRe));
                }
                let (d_ok, d_m, _, d_err) = eval_doc(&mut engine, &d_d, root, plane_id);
                let d_vol = d_m.as_ref().map_or(f64::NAN, |m| m.volume);
                let place_ok = d_ok && d_m.as_ref().is_some_and(|m| match later {
                    "Chamfer" => m.face_at([ep[0], front_y + 0.5, 19.5], [0., -FRAC_1_SQRT_2, FRAC_1_SQRT_2]).is_some(),
                    "Fillet" => m.face_at([ep[0], front_y + 0.3, 19.7], [0., -FRAC_1_SQRT_2, FRAC_1_SQRT_2]).is_some(),
                    "HoleFace" => m.face_at([fp[0], fp[1], 16.], [0., 0., 1.]).is_some(),
                    "SketchFaceExtrude" => m.face_at([fp[0], fp[1], 23.], [0., 0., 1.]).is_some(),
                    "ShellOpen" => m.face_at([fp[0], fp[1], 1.], [0., 0., 1.]).is_some(),
                    "UpToFace" => m.face_at([fp[0] + 1.5, fp[1], 18.], [-1., 0., 0.]).is_some(),
                    "PlaneAboveFinish" => m.exact_bounds.is_some_and(|[lo, hi]| near(lo[2], 25., 1e-4) && near(hi[2], 28., 1e-4)),
                    _ => false,
                });
                rows.push(format!(
                    "merged42\t{label}\t{later}\t{tname}\t{b_ok}\t{raw_ok}\t{s_ok}\t{d_ok}\tn/a\t{d_vol:.3}\t{place_ok}\t{raw_err}\t{d_err}"
                ));
            }
        }
    }

    // 2 half-merged edges (`orig_far` at [-25,-15,20])
    for init_whole in [false, true] {
        for (tname, nw, nk, rt_keep) in [
            (if init_whole { "whole_on_to_off" } else { "whole_off_to_on" }, Some(!init_whole), None, false),
            ("keep_on_to_off", None, Some(false), false),
            ("keep_on_off_on", None, Some(true), true),
        ] {
            let mut doc = Document::new();
            let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
            let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-25., -15., 20.]);
            let wrapper = doc.wrap_body(boss, |d| d.mirror_with_mode(boss, Plane3::Yz, -17., true, init_whole)).unwrap();
            let (b_ok, _, b_failed, _) = eval_doc(&mut engine, &doc, ch, None);
            let json0 = doc.to_json();

            let mut d_raw = Document::from_json(&json0).unwrap();
            if rt_keep { assert!(d_raw.set_mirror(wrapper, Plane3::Yz, -17., false)); assert!(d_raw.set_mirror(wrapper, Plane3::Yz, -17., true)); }
            else if let Some(w) = nw { assert!(d_raw.set_whole_body(wrapper, w)); }
            else if let Some(k) = nk { assert!(d_raw.set_mirror(wrapper, Plane3::Yz, -17., k)); }
            let (raw_ok, _, _, raw_err) = eval_doc(&mut engine, &d_raw, ch, None);

            let mut d_s = Document::from_json(&json0).unwrap();
            if rt_keep {
                assert!(toggle_with_rule(&mut d_s, wrapper, None, Some(false), &b_failed, RuleVariant::StrictRe));
                let (_, _, fm, _) = eval_doc(&mut engine, &d_s, ch, None);
                assert!(toggle_with_rule(&mut d_s, wrapper, None, Some(true), &fm, RuleVariant::StrictRe));
            } else {
                assert!(toggle_with_rule(&mut d_s, wrapper, nw, nk, &b_failed, RuleVariant::StrictRe));
            }
            let (s_ok, _, _, _) = eval_doc(&mut engine, &d_s, ch, None);

            let mut d_d = Document::from_json(&json0).unwrap();
            if rt_keep {
                assert!(toggle_with_rule(&mut d_d, wrapper, None, Some(false), &b_failed, RuleVariant::DeltaRe));
                let (_, _, fm, _) = eval_doc(&mut engine, &d_d, ch, None);
                assert!(toggle_with_rule(&mut d_d, wrapper, None, Some(true), &fm, RuleVariant::DeltaRe));
            } else {
                assert!(toggle_with_rule(&mut d_d, wrapper, nw, nk, &b_failed, RuleVariant::DeltaRe));
            }
            let (d_ok, d_m, _, d_err) = eval_doc(&mut engine, &d_d, ch, None);
            let d_vol = d_m.as_ref().map_or(f64::NAN, |m| m.volume);
            let place_ok = d_ok && d_m.as_ref().is_some_and(|m| m.face_at([-24.5, -15., 19.5], [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2]).is_some());
            rows.push(format!(
                "half_merged\torig_far_w{init_whole}\tChamfer\t{tname}\t{b_ok}\t{raw_ok}\t{s_ok}\t{d_ok}\tn/a\t{d_vol:.3}\t{place_ok}\t{raw_err}\t{d_err}"
            ));
        }
    }

    // 1 overlapping parallel blind hole (`overlapping_hole_linear_s6/HoleFace`)
    {
        let mut doc = Document::new();
        let plate = make_plate(&mut doc, 20.);
        let m0 = build_exact(&mut engine, &doc, plate);
        let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
        let f = m0.face_at(at.point, at.normal).unwrap() as usize;
        let n = m0.face_name(f).unwrap().clone();
        let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
        let h1 = doc.hole(plate, 10., Some(8.), at).unwrap();
        doc.set_pick_names(h1, vec![Some(n)]);
        let m1 = build_exact(&mut engine, &doc, h1);
        let at2 = FacePick { point: [-20., -15., 12.], normal: [0., 0., 1.] };
        let f2 = m1.face_at(at2.point, at2.normal).unwrap() as usize;
        let n2 = m1.face_name(f2).unwrap().clone();
        let (at2, n2) = m1.anchored_hole_entry(&n2, at2).unwrap_or((at2, n2));
        let h2 = doc.hole(h1, 3., Some(4.), at2).unwrap();
        doc.set_pick_names(h2, vec![Some(n2)]);
        let wrapper = doc.wrap_body(h1, |d| Some(linear_x(d, h1, 6., 2, false))).unwrap();
        let (b_ok, _, b_failed, _) = eval_doc(&mut engine, &doc, h2, None);
        let json0 = doc.to_json();

        for (tname, steps) in [
            ("whole_off_to_on", vec![(Some(true), None)]),
            ("whole_off_on_off", vec![(Some(true), None), (Some(false), None)]),
        ] {
            let mut d_raw = Document::from_json(&json0).unwrap();
            for &(nw, _) in &steps { assert!(d_raw.set_whole_body(wrapper, nw.unwrap())); }
            let (raw_ok, _, _, raw_err) = eval_doc(&mut engine, &d_raw, h2, None);

            let mut d_s = Document::from_json(&json0).unwrap();
            let mut fb = b_failed.clone();
            for &(nw, nk) in &steps {
                assert!(toggle_with_rule(&mut d_s, wrapper, nw, nk, &fb, RuleVariant::StrictRe));
                fb = eval_doc(&mut engine, &d_s, h2, None).2;
            }
            let (s_ok, _, _, _) = eval_doc(&mut engine, &d_s, h2, None);

            let mut d_d = Document::from_json(&json0).unwrap();
            let mut fb = b_failed.clone();
            for &(nw, nk) in &steps {
                assert!(toggle_with_rule(&mut d_d, wrapper, nw, nk, &fb, RuleVariant::DeltaRe));
                fb = eval_doc(&mut engine, &d_d, h2, None).2;
            }
            let (d_ok, d_m, _, d_err) = eval_doc(&mut engine, &d_d, h2, None);
            let d_vol = d_m.as_ref().map_or(f64::NAN, |m| m.volume);
            let place_ok = d_ok && d_m.as_ref().is_some_and(|m| m.face_at([-20., -15., 8.], [0., 0., 1.]).is_some());
            rows.push(format!(
                "overlapping_hole\toverlapping_hole_linear_s6\tHoleFace\t{tname}\t{b_ok}\t{raw_ok}\t{s_ok}\t{d_ok}\tn/a\t{d_vol:.3}\t{place_ok}\t{raw_err}\t{d_err}"
            ));
        }
    }

    let _ = HashMap::<u64, u64>::new();
    std::fs::write(out_dir().join("toggle_nested_merged.tsv"), rows.join("\n") + "\n").unwrap();
    eprintln!("Table 6 rows={}", rows.len() - 1);
}
