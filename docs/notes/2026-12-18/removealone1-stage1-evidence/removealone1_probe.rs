//! Measurement probe for removealone1 (stage 1: no product source changed).
//! Prints TSV tables to stdout under tagged section markers.
use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, PickName,
    Plane, Plane3, ProjectedCurve, RepeatReference, RepeatReferenceKind, Segment, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, HoleSpec, ItemId, Kind, PatternDirection,
    PatternKind, PlaneFace, PlaneSupport, ReferencePlane, ShapeKind,
};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Original {
    Boss,
    Pocket,
    Hole,
    WholeBody,
}

impl Original {
    const ALL: [Self; 4] = [Self::Boss, Self::Pocket, Self::Hole, Self::WholeBody];
    fn name(self) -> &'static str {
        match self {
            Self::Boss => "boss",
            Self::Pocket => "pocket",
            Self::Hole => "hole",
            Self::WholeBody => "whole_body",
        }
    }
    fn whole_body_default(self) -> bool {
        matches!(self, Self::WholeBody)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RepeatKindSpec {
    Linear1D,
    Linear2D,
    Circular,
    Mirror,
}

impl RepeatKindSpec {
    const ALL: [Self; 4] = [Self::Linear1D, Self::Linear2D, Self::Circular, Self::Mirror];
    fn name(self) -> &'static str {
        match self {
            Self::Linear1D => "linear_1d",
            Self::Linear2D => "linear_2d",
            Self::Circular => "circular",
            Self::Mirror => "mirror",
        }
    }
    /// Maps a point and normal on the original to the chosen copy (copy 2 / row 2 col 2 / mirror copy).
    fn map_copy(self, p: P3, n: P3) -> (P3, P3) {
        match self {
            Self::Linear1D => ([p[0] + 30., p[1], p[2]], n),
            Self::Linear2D => ([p[0] + 30., p[1] + 30., p[2]], n),
            Self::Circular => ([-p[1], p[0], p[2]], [-n[1], n[0], n[2]]),
            Self::Mirror => ([-p[0], p[1], p[2]], [-n[0], n[1], n[2]]),
        }
    }
    fn map_edge_point(self, p: P3) -> P3 {
        self.map_copy(p, [0., 0., 1.]).0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FeatureSpec {
    Chamfer,
    Fillet,
    SketchExtrude,
    Hole,
    Shell,
    UpToFace,
    Plane,
}

impl FeatureSpec {
    const ALL: [Self; 7] = [
        Self::Chamfer,
        Self::Fillet,
        Self::SketchExtrude,
        Self::Hole,
        Self::Shell,
        Self::UpToFace,
        Self::Plane,
    ];
    fn name(self) -> &'static str {
        match self {
            Self::Chamfer => "chamfer",
            Self::Fillet => "fillet",
            Self::SketchExtrude => "sketch_extrude",
            Self::Hole => "hole",
            Self::Shell => "shell",
            Self::UpToFace => "up_to_face",
            Self::Plane => "plane",
        }
    }
}

fn sanitize(s: &str) -> String {
    s.replace('\t', " ").replace('\n', " ").replace('\r', " ")
}

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let solid = doc.tagged_solid_of(id).ok_or_else(|| format!("no solid for {id}"))?;
    let m = engine.build_within(&solid, CPU).map_err(|e| e.message)?;
    if !m.exact {
        return Err(format!("not exact: {:?}", m.approximation_reason()));
    }
    Ok(m)
}

/// Extract the exact `"pick_names": [...]` JSON slice for item `id` from `doc.to_json()`.
fn item_pick_names_json(doc: &Document, id: ItemId) -> String {
    let json = doc.to_json();
    let needle = format!("\n    {{\n      \"id\": {id},");
    let Some(start) = json.find(&needle) else {
        return String::new();
    };
    let rest = &json[start + 1..];
    let item_end = rest[1..].find("\n    {").map_or(rest.len(), |i| i + 1);
    let block = &rest[..item_end];
    let Some(pk) = block.find("\"pick_names\":") else {
        return "[]".into();
    };
    let after = &block[pk..];
    // Scan balanced brackets for the pick_names array.
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut end = after.len();
    for (idx, ch) in after.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    end = idx + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    sanitize(&after[..end])
}

fn fmt_surface(s: &solid_engine::SurfaceName) -> String {
    let mut out = format!("{}:{}", s.item, s.role);
    if let Some(c) = s.curve {
        out.push_str(&format!("(c{c})"));
    }
    if !s.parents.is_empty() {
        let ps: Vec<_> = s.parents.iter().map(fmt_surface).collect();
        out.push_str(&format!("[{}]", ps.join(",")));
    }
    out
}

fn fmt_pick(p: &PickName) -> String {
    let faces: Vec<_> = p.faces.iter().map(fmt_surface).collect();
    let mut out = format!("faces=[{}]", faces.join("; "));
    if !p.ends.is_empty() {
        let ends: Vec<_> = p
            .ends
            .iter()
            .map(|e| format!("[{}]", e.iter().map(fmt_surface).collect::<Vec<_>>().join(";")))
            .collect();
        out.push_str(&format!(" ends=[{}]", ends.join(",")));
    }
    if !p.removed_owners.is_empty() {
        let ro: Vec<_> = p.removed_owners.iter().map(|(k, v)| format!("{k}={v}")).collect();
        out.push_str(&format!(" removed_owners={{{}}}", ro.join(",")));
    }
    out.push_str(&format!(" desc=\"{}\"", p.description));
    sanitize(&out)
}

#[derive(Clone, Debug)]
struct EvalResult {
    ok: bool,
    vol: Option<f64>,
    exact: bool,
    failed_rows: String,
}

fn eval_doc(
    engine: &mut MeshEngine,
    doc: &Document,
    root: ItemId,
    is_plane: bool,
    plane_id: Option<ItemId>,
) -> EvalResult {
    if is_plane {
        let pid = plane_id.unwrap();
        let Some(solid) = doc.reference_plane_query(pid) else {
            return EvalResult {
                ok: false,
                vol: None,
                exact: false,
                failed_rows: format!("{}: no reference_plane_query", doc.item(pid).map_or("Plane", |i| i.name.as_str())),
            };
        };
        match engine.build_within(&solid, CPU) {
            Ok(m) => {
                if let Some(err) = &m.sketch_error {
                    EvalResult {
                        ok: false,
                        vol: None,
                        exact: m.exact,
                        failed_rows: format!("{}: {}", doc.item(pid).unwrap().name, sanitize(&err.message)),
                    }
                } else if m.sketch_frame.is_some() {
                    let pos = m.sketch_frame.unwrap().position;
                    EvalResult {
                        ok: true,
                        vol: Some(pos[2]), // z-coordinate of plane as numeric check
                        exact: true,
                        failed_rows: String::new(),
                    }
                } else {
                    EvalResult {
                        ok: false,
                        vol: None,
                        exact: m.exact,
                        failed_rows: format!("{}: no sketch_frame", doc.item(pid).unwrap().name),
                    }
                }
            }
            Err(e) => EvalResult {
                ok: false,
                vol: None,
                exact: false,
                failed_rows: format!("{}: {}", doc.item(pid).unwrap().name, sanitize(&e.message)),
            },
        }
    } else {
        // First try direct root exact build with full CPU budget; if it succeeds exact, we're OK.
        // Also run build_history on failure (or always) to capture every failed row's exact sentence.
        let hb = doc
            .build_history(root, engine, &|| false)
            .expect("build_history not cancelled");
        let mut failures = Vec::new();
        for id in doc.tree_order() {
            if let Some(row) = hb.rows.get(&id) {
                if let Some(fail) = &row.failure {
                    let name = doc.item(id).map_or("?", |i| i.name.as_str());
                    let wait = if row.waiting_for.is_some() { "[waiting] " } else { "" };
                    failures.push(format!("{wait}{name}: {}", sanitize(&fail.message)));
                }
            }
        }
        let root_row = hb.rows.get(&root);
        let root_ok = failures.is_empty() && root_row.is_some_and(|r| r.mesh.is_some() && r.failure.is_none());
        let vol = root_row.and_then(|r| r.mesh.as_ref()).map(|m| m.volume);
        let exact = root_row.and_then(|r| r.mesh.as_ref()).is_some_and(|m| m.exact);
        EvalResult {
            ok: root_ok,
            vol,
            exact,
            failed_rows: failures.join(" || "),
        }
    }
}

struct OrigGeom {
    orig_id: ItemId,
    plate_id: Option<ItemId>,
    /// Edge point on the original for Chamfer/Fillet.
    edge_pt: P3,
    /// Flat face point & outward normal on the original for Sketch/Hole/Shell/UpToFace/Plane.
    face_pt: P3,
    face_normal: P3,
    /// Reference point on the far plate (for unrelated finish in neighbours).
    far_edge_pt: P3,
}

fn make_original(doc: &mut Document, engine: &mut MeshEngine, orig: Original) -> OrigGeom {
    match orig {
        Original::Boss => {
            let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] })
                .unwrap();
            let plate = doc.extrude(s_plate, 10.).unwrap();
            let m = build_exact(engine, doc, plate).unwrap();
            let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation))
                .unwrap();
            let c = to_local(fr, [-20., -15., 10.]);
            doc.try_sketch_add(sk, Outline::Rect { center: c, size: [10., 10.] })
                .unwrap();
            let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
            OrigGeom {
                orig_id: boss,
                plate_id: Some(plate),
                edge_pt: [-15., -15., 20.],
                face_pt: [-20., -15., 20.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [50., 50., 5.],
            }
        }
        Original::Pocket => {
            let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] })
                .unwrap();
            let plate = doc.extrude(s_plate, 20.).unwrap();
            let m = build_exact(engine, doc, plate).unwrap();
            let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation))
                .unwrap();
            let c = to_local(fr, [-20., -15., 20.]);
            doc.try_sketch_add(sk, Outline::Rect { center: c, size: [10., 10.] })
                .unwrap();
            let (pocket, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -8.).unwrap();
            OrigGeom {
                orig_id: pocket,
                plate_id: Some(plate),
                edge_pt: [-15., -15., 20.],
                face_pt: [-20., -15., 12.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [50., 50., 10.],
            }
        }
        Original::Hole => {
            let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] })
                .unwrap();
            let plate = doc.extrude(s_plate, 20.).unwrap();
            let m = build_exact(engine, doc, plate).unwrap();
            let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
            let f = m.face_at(at.point, at.normal).unwrap() as usize;
            let fname = m.face_name(f).unwrap().clone();
            let (at, fname) = m.anchored_hole_entry(&fname, at).unwrap_or((at, fname));
            let hole = doc.hole(plate, 10., Some(8.), at).unwrap();
            doc.set_pick_names(hole, vec![Some(fname)]);
            OrigGeom {
                orig_id: hole,
                plate_id: Some(plate),
                edge_pt: [-15., -15., 20.],
                face_pt: [-20., -15., 12.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [50., 50., 10.],
            }
        }
        Original::WholeBody => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] })
                .unwrap();
            let body = doc.extrude(s, 20.).unwrap();
            OrigGeom {
                orig_id: body,
                plate_id: None,
                edge_pt: [-12., -15., 20.],
                face_pt: [-20., -15., 20.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [-28., -23., 10.],
            }
        }
    }
}

fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [pt[0] - fr.position[0], pt[1] - fr.position[1], pt[2] - fr.position[2]];
    [d[0] * u[0] + d[1] * u[1] + d[2] * u[2], d[0] * v[0] + d[1] * v[1] + d[2] * v[2]]
}

fn add_repeat(doc: &mut Document, target: ItemId, rep: RepeatKindSpec, whole_body: bool) -> ItemId {
    let id = match rep {
        RepeatKindSpec::Linear1D => doc
            .pattern(target, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 })
            .unwrap(),
        RepeatKindSpec::Linear2D => doc
            .pattern(
                target,
                PatternKind::LinearGrid {
                    axis: Some(Axis::X),
                    spacing: 30.,
                    count: 2,
                    second: PatternDirection { axis: Axis::Y, spacing: 30., count: 2 },
                },
            )
            .unwrap(),
        RepeatKindSpec::Circular => doc
            .pattern(
                target,
                PatternKind::Circular { axis: Axis::Z, center: [0., 0., 0.], angle: 90., count: 2 },
            )
            .unwrap(),
        RepeatKindSpec::Mirror => doc
            .mirror_with_mode(target, Plane3::Yz, 0., true, whole_body)
            .unwrap(),
    };
    if rep != RepeatKindSpec::Mirror {
        let cur = doc.item(id).unwrap().kind.whole_body().unwrap();
        if cur != whole_body {
            assert!(doc.set_whole_body(id, whole_body));
        }
    }
    id
}

struct AddedFeature {
    /// Root body to evaluate (for Plane, this is the stock body, while `plane_id` is Some).
    root: ItemId,
    /// Item that holds the saved `pick_names` for inspection.
    holder: ItemId,
    is_plane: bool,
    plane_id: Option<ItemId>,
    /// Whether pick is an edge (true) or face (false), plus point/normal on target body.
    is_edge: bool,
    pick_pt: P3,
    pick_normal: P3,
}

fn add_later_feature(
    doc: &mut Document,
    engine: &mut MeshEngine,
    target: ItemId,
    feat: FeatureSpec,
    edge_pt: P3,
    face_pt: P3,
    face_normal: P3,
) -> Result<AddedFeature, String> {
    let m = build_exact(engine, doc, target)?;
    match feat {
        FeatureSpec::Chamfer => {
            let e = m.edge_at(edge_pt).ok_or_else(|| format!("no edge at {edge_pt:?}"))? as usize;
            let name = m.edge_name_at(e, edge_pt).ok_or("no edge_name_at")?;
            let id = doc.chamfer(target, 1.0, vec![edge_pt]).ok_or("chamfer failed")?;
            doc.set_pick_names(id, vec![Some(name)]);
            Ok(AddedFeature {
                root: id,
                holder: id,
                is_plane: false,
                plane_id: None,
                is_edge: true,
                pick_pt: edge_pt,
                pick_normal: [0.; 3],
            })
        }
        FeatureSpec::Fillet => {
            let e = m.edge_at(edge_pt).ok_or_else(|| format!("no edge at {edge_pt:?}"))? as usize;
            let name = m.edge_name_at(e, edge_pt).ok_or("no edge_name_at")?;
            let id = doc.fillet(target, 1.0, vec![edge_pt]).ok_or("fillet failed")?;
            doc.set_pick_names(id, vec![Some(name)]);
            Ok(AddedFeature {
                root: id,
                holder: id,
                is_plane: false,
                plane_id: None,
                is_edge: true,
                pick_pt: edge_pt,
                pick_normal: [0.; 3],
            })
        }
        FeatureSpec::SketchExtrude => {
            let f = m.face_at(face_pt, face_normal).ok_or_else(|| format!("no face at {face_pt:?}"))? as usize;
            let (name, grid, plane) = m.sketch_support(f).ok_or("no sketch_support")?;
            let fr = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, target, name, grid, plane, (fr.position, fr.rotation))?;
            let c = to_local(fr, face_pt);
            doc.try_sketch_add(sk, Outline::Circle { center: c, radius: 2. })?;
            let (root, _) = doc.extrude_on_body(CombineMode::Union, target, sk, 3.)?;
            Ok(AddedFeature {
                root,
                holder: sk,
                is_plane: false,
                plane_id: None,
                is_edge: false,
                pick_pt: face_pt,
                pick_normal: face_normal,
            })
        }
        FeatureSpec::Hole => {
            let at = FacePick { point: face_pt, normal: face_normal };
            let f = m.face_at(face_pt, face_normal).ok_or_else(|| format!("no face at {face_pt:?}"))? as usize;
            let fname = m.face_name(f).ok_or("no face_name")?.clone();
            let (at, fname) = m.anchored_hole_entry(&fname, at).unwrap_or((at, fname));
            let id = doc.hole(target, 3., Some(4.), at).ok_or("hole failed")?;
            doc.set_pick_names(id, vec![Some(fname)]);
            Ok(AddedFeature {
                root: id,
                holder: id,
                is_plane: false,
                plane_id: None,
                is_edge: false,
                pick_pt: face_pt,
                pick_normal: face_normal,
            })
        }
        FeatureSpec::Shell => {
            let at = FacePick { point: face_pt, normal: face_normal };
            let f = m.face_at(face_pt, face_normal).ok_or_else(|| format!("no face at {face_pt:?}"))? as usize;
            let fname = m.face_name(f).ok_or("no face_name")?.clone();
            let id = doc.shell(target, 1.0, Some(at)).ok_or("shell failed")?;
            doc.set_pick_names(id, vec![Some(fname)]);
            Ok(AddedFeature {
                root: id,
                holder: id,
                is_plane: false,
                plane_id: None,
                is_edge: false,
                pick_pt: face_pt,
                pick_normal: face_normal,
            })
        }
        FeatureSpec::UpToFace => {
            let f = m.face_at(face_pt, face_normal).ok_or_else(|| format!("no face at {face_pt:?}"))? as usize;
            let fname = m.face_name(f).ok_or("no face_name")?.clone();
            // Sketch at z = -2, circle radius 2 directly under face_pt, cutting +Z up to face_pt.
            let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).ok_or("sketch failed")?;
            doc.try_sketch_add(sk, Outline::Circle { center: [face_pt[0], face_pt[1]], radius: 2. })?;
            let (cut, _) = doc.extrude_on_body(CombineMode::Cut, target, sk, 5.)?;
            doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(fname))?;
            Ok(AddedFeature {
                root: cut,
                holder: cut,
                is_plane: false,
                plane_id: None,
                is_edge: false,
                pick_pt: face_pt,
                pick_normal: face_normal,
            })
        }
        FeatureSpec::Plane => {
            let f = m.face_at(face_pt, face_normal).ok_or_else(|| format!("no face at {face_pt:?}"))? as usize;
            let (name, grid, plane) = m.sketch_support(f).ok_or("no sketch_support")?;
            let pid = doc.add_reference_plane(
                ReferencePlane {
                    support: PlaneSupport::Face(PlaneFace { target, grid, plane }),
                    offset: 5.,
                },
                vec![name],
            )?;
            Ok(AddedFeature {
                root: target,
                holder: pid,
                is_plane: true,
                plane_id: Some(pid),
                is_edge: false,
                pick_pt: face_pt,
                pick_normal: face_normal,
            })
        }
    }
}

fn body_pick_at(engine: &mut MeshEngine, doc: &Document, body_id: ItemId, is_edge: bool, pt: P3, normal: P3) -> String {
    let Ok(m) = build_exact(engine, doc, body_id) else {
        return "<body failed>".into();
    };
    if is_edge {
        match m.edge_at(pt).and_then(|e| m.edge_name_at(e as usize, pt)) {
            Some(p) => fmt_pick(&p),
            None => "<no edge>".into(),
        }
    } else {
        match m.face_at(pt, normal).and_then(|f| m.face_name(f as usize).cloned()) {
            Some(p) => fmt_pick(&p),
            None => "<no face>".into(),
        }
    }
}

fn ground_truth_eval(
    engine: &mut MeshEngine,
    orig: Original,
    feat: FeatureSpec,
) -> EvalResult {
    let mut doc = Document::new();
    let g = make_original(&mut doc, engine, orig);
    let added = match add_later_feature(&mut doc, engine, g.orig_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
        Ok(a) => a,
        Err(e) => return EvalResult { ok: false, vol: None, exact: false, failed_rows: e },
    };
    eval_doc(engine, &doc, added.root, added.is_plane, added.plane_id)
}

fn run_delete_cycle(
    engine: &mut MeshEngine,
    doc: &mut Document,
    repeat_id: ItemId,
    orig_id: ItemId,
    added: &AddedFeature,
    gt: Option<&EvalResult>,
) -> String {
    let plan = doc.delete_plan(&[repeat_id], &HashSet::new()).unwrap();
    let plan_built_on: Vec<_> = plan
        .built_on
        .iter()
        .map(|&id| doc.item(id).unwrap().name.clone())
        .collect();
    let plan_alone = plan.alone_label().unwrap_or("<none>").to_owned();

    let saved_before = item_pick_names_json(doc, added.holder);
    let before = eval_doc(engine, doc, added.root, added.is_plane, added.plane_id);
    let items_before = doc.items().to_vec();
    let count_before = items_before.len();

    let del_res = doc.delete_rows(&[repeat_id], &HashSet::new());
    let (del_ok, del_msg) = match del_res {
        Ok((_, msg, _)) => (true, msg),
        Err(e) => (false, e),
    };
    let count_after = doc.items().len();
    let saved_after = item_pick_names_json(doc, added.holder);
    let after_root = if added.is_plane { orig_id } else { added.root };
    let after = eval_doc(engine, doc, after_root, added.is_plane, added.plane_id);
    let body_after = body_pick_at(engine, doc, orig_id, added.is_edge, added.pick_pt, added.pick_normal);
    let items_after = doc.items().to_vec();

    // Check work loss / silent wrong part
    let mut work_loss = String::from("none");
    if !del_ok {
        work_loss = format!("DELETE_ERR:{}", sanitize(&del_msg));
    } else if count_after + 1 != count_before {
        work_loss = format!("ITEM_COUNT:{count_before}->{count_after}");
    } else if doc.item(added.holder).is_none() {
        work_loss = "HOLDER_REMOVED".into();
    } else if after.ok {
        if let Some(gt) = gt {
            if let (Some(v), Some(gv)) = (after.vol, gt.vol) {
                if (v - gv).abs() > 1e-4 {
                    work_loss = format!("VOL_DIFF:{v:.6}_vs_gt_{gv:.6}");
                }
            }
        }
    }

    // Undo
    let undo_did = doc.undo();
    let undo_items_eq = doc.items() == items_before.as_slice();
    let undo_eval = eval_doc(engine, doc, added.root, added.is_plane, added.plane_id);
    let undo_matches = undo_did
        && undo_items_eq
        && undo_eval.ok == before.ok
        && undo_eval.failed_rows == before.failed_rows
        && match (undo_eval.vol, before.vol) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-5,
            (None, None) => true,
            _ => false,
        };

    // Redo
    let redo_did = doc.redo();
    let redo_items_eq = doc.items() == items_after.as_slice();
    let redo_eval = eval_doc(engine, doc, after_root, added.is_plane, added.plane_id);
    let redo_matches = redo_did
        && redo_items_eq
        && redo_eval.ok == after.ok
        && redo_eval.failed_rows == after.failed_rows;

    // Save + reopen
    let json = doc.to_json();
    let reopened = Document::from_json(&json).expect("reopen json");
    let reopen_eval = eval_doc(engine, &reopened, after_root, added.is_plane, added.plane_id);
    let reopen_matches = reopen_eval.ok == after.ok && reopen_eval.failed_rows == after.failed_rows;

    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        plan.asks(),
        plan_built_on.join(","),
        sanitize(&plan_alone),
        if before.ok { "OK" } else { "FAIL" },
        before.vol.map_or(String::new(), |v| format!("{v:.6}")),
        sanitize(&before.failed_rows),
        if after.ok { "OK" } else { "FAIL" },
        after.vol.map_or(String::new(), |v| format!("{v:.6}")),
        sanitize(&after.failed_rows),
        undo_matches,
        redo_matches,
        reopen_matches,
        sanitize(&reopen_eval.failed_rows),
        work_loss,
        saved_before,
        saved_after,
        body_after,
        sanitize(&del_msg),
    )
}

#[test]
fn probe_main_table() {
    let mut engine = MeshEngine::new();
    println!("===MAIN_TABLE_BEGIN===");
    println!("original\trepeat\tfeature\tvariant\tplan_asks\tplan_built_on\tplan_alone\tbefore_ok\tbefore_vol\tbefore_err\tafter_ok\tafter_vol\tafter_err\tundo_ok\tredo_ok\treopen_ok\treopen_err\twork_loss\tsaved_before\tsaved_after\tbody_after\tdel_msg");

    // Precompute ground truths (original + later feature without repeat)
    let mut gts = std::collections::HashMap::new();
    for orig in Original::ALL {
        for feat in FeatureSpec::ALL {
            gts.insert((orig, feat), ground_truth_eval(&mut engine, orig, feat));
        }
    }

    for orig in Original::ALL {
        let whole = orig.whole_body_default();
        for rep in RepeatKindSpec::ALL {
            for feat in FeatureSpec::ALL {
                let gt = &gts[&(orig, feat)];
                // 1. Main cell: original -> repeat -> later on original -> delete repeat alone
                {
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    let rep_id = add_repeat(&mut doc, g.orig_id, rep, whole);
                    match add_later_feature(&mut doc, &mut engine, rep_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
                        Ok(added) => {
                            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, Some(gt));
                            println!("{}\t{}\t{}\toriginal\t{row}", orig.name(), rep.name(), feat.name());
                        }
                        Err(e) => {
                            println!("{}\t{}\t{}\toriginal\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", orig.name(), rep.name(), feat.name(), sanitize(&e));
                        }
                    }
                }

                // 2. Control 1 (before_wrap): original -> later on original -> wrap_body(orig, repeat) -> delete repeat alone
                {
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    match add_later_feature(&mut doc, &mut engine, g.orig_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
                        Ok(added) => {
                            let wrapped = doc.wrap_body(g.orig_id, |d| Some(add_repeat(d, g.orig_id, rep, whole)));
                            if let Some(rep_id) = wrapped {
                                // For Plane, wrap_body doesn't auto-repoint PlaneSupport, check what target plane holds.
                                let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, Some(gt));
                                println!("{}\t{}\t{}\tctrl_before_wrap\t{row}", orig.name(), rep.name(), feat.name());
                            } else {
                                println!("{}\t{}\t{}\tctrl_before_wrap\t\t\t\tNOT_BUILT\t\twrap_body returned None\t\t\t\t\t\t\t\t\t\t\t\t", orig.name(), rep.name(), feat.name());
                            }
                        }
                        Err(e) => {
                            println!("{}\t{}\t{}\tctrl_before_wrap\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", orig.name(), rep.name(), feat.name(), sanitize(&e));
                        }
                    }
                }

                // 2b. For WholeBody also test ctrl_before_root: original -> later -> repeat at root -> delete repeat alone
                if orig == Original::WholeBody && feat != FeatureSpec::Plane {
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    if let Ok(mut added) = add_later_feature(&mut doc, &mut engine, g.orig_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
                        let rep_id = add_repeat(&mut doc, added.root, rep, true);
                        let orig_root = added.root;
                        added.root = rep_id;
                        // Eval before = rep_id; after delete repeat, root is orig_root!
                        let plan = doc.delete_plan(&[rep_id], &HashSet::new()).unwrap();
                        let before = eval_doc(&mut engine, &doc, rep_id, false, None);
                        let items_before = doc.items().to_vec();
                        let del_msg = doc.delete_rows(&[rep_id], &HashSet::new()).unwrap().1;
                        let after = eval_doc(&mut engine, &doc, orig_root, false, None);
                        let undo_ok = doc.undo() && doc.items() == items_before.as_slice()
                            && eval_doc(&mut engine, &doc, rep_id, false, None).ok == before.ok;
                        let redo_ok = doc.redo() && eval_doc(&mut engine, &doc, orig_root, false, None).ok == after.ok;
                        let reopened = Document::from_json(&doc.to_json()).unwrap();
                        let reopen_eval = eval_doc(&mut engine, &reopened, orig_root, false, None);
                        let reopen_ok = reopen_eval.ok == after.ok && reopen_eval.failed_rows == after.failed_rows;
                        println!(
                            "{}\t{}\t{}\tctrl_before_root\t{}\t\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tnone\t\t\t\t{}",
                            orig.name(), rep.name(), feat.name(),
                            plan.asks(),
                            plan.alone_label().unwrap_or("<none>"),
                            if before.ok { "OK" } else { "FAIL" },
                            before.vol.map_or(String::new(), |v| format!("{v:.6}")),
                            sanitize(&before.failed_rows),
                            if after.ok { "OK" } else { "FAIL" },
                            after.vol.map_or(String::new(), |v| format!("{v:.6}")),
                            sanitize(&after.failed_rows),
                            undo_ok, redo_ok, reopen_ok,
                            sanitize(&reopen_eval.failed_rows),
                            sanitize(&del_msg),
                        );
                    }
                }

                // 3. Control 2 (copy): original -> repeat -> later on COPY -> delete repeat alone
                {
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    let rep_id = add_repeat(&mut doc, g.orig_id, rep, whole);
                    let c_edge = rep.map_edge_point(g.edge_pt);
                    let (c_face, c_norm) = rep.map_copy(g.face_pt, g.face_normal);
                    match add_later_feature(&mut doc, &mut engine, rep_id, feat, c_edge, c_face, c_norm) {
                        Ok(added) => {
                            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
                            println!("{}\t{}\t{}\tctrl_copy\t{row}", orig.name(), rep.name(), feat.name());
                        }
                        Err(e) => {
                            println!("{}\t{}\t{}\tctrl_copy\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", orig.name(), rep.name(), feat.name(), sanitize(&e));
                        }
                    }
                }
            }
        }
    }
    println!("===MAIN_TABLE_END===");
}

#[test]
fn probe_extra_cells() {
    let mut engine = MeshEngine::new();
    println!("===EXTRA_TABLE_BEGIN===");
    println!("category\tcase\tplan_asks\tplan_built_on\tplan_alone\tbefore_ok\tbefore_vol\tbefore_err\tafter_ok\tafter_vol\tafter_err\tundo_ok\tredo_ok\treopen_ok\treopen_err\twork_loss\tsaved_before\tsaved_after\tbody_after\tdel_msg");

    // 1. Boss repeated as whole_body=true (default of Document::pattern for Union!)
    for rep in RepeatKindSpec::ALL {
        for feat in [FeatureSpec::Chamfer, FeatureSpec::SketchExtrude, FeatureSpec::Hole, FeatureSpec::Shell, FeatureSpec::UpToFace, FeatureSpec::Plane] {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::Boss);
            let rep_id = add_repeat(&mut doc, g.orig_id, rep, true);
            // Note: for whole_body=true on 100x100 plate, spacing=30 overlaps plates! Use spacing=120 / offset=60 so whole bodies don't overlap.
            match rep {
                RepeatKindSpec::Linear1D => { doc.set_pattern(rep_id, PatternKind::Linear { axis: Axis::X, spacing: 120., count: 2 }); }
                RepeatKindSpec::Linear2D => { doc.set_pattern(rep_id, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 120., count: 2, second: PatternDirection { axis: Axis::Y, spacing: 120., count: 2 } }); }
                RepeatKindSpec::Circular => { doc.set_pattern(rep_id, PatternKind::Circular { axis: Axis::Z, center: [0., -200., 0.], angle: 90., count: 2 }); }
                RepeatKindSpec::Mirror => { doc.set_mirror_plane(rep_id, Plane3::Yz, 60., true); }
            }
            let gt = ground_truth_eval(&mut engine, Original::Boss, feat);
            match add_later_feature(&mut doc, &mut engine, rep_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
                Ok(added) => {
                    let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, Some(&gt));
                    println!("boss_whole_body\t{}_{}\t{row}", rep.name(), feat.name());
                }
                Err(e) => println!("boss_whole_body\t{}_{}\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", rep.name(), feat.name(), sanitize(&e)),
            }
        }
    }

    // 2. Pocket & Hole FLOOR edges (both faces belong to the repeated feature)
    for (orig, label, edge_pt) in [
        (Original::Pocket, "pocket_floor", [-15., -15., 12.]),
        (Original::Hole, "hole_floor", [-15., -15., 12.]),
    ] {
        for rep in RepeatKindSpec::ALL {
            for feat in [FeatureSpec::Chamfer, FeatureSpec::Fillet] {
                let mut doc = Document::new();
                let g = make_original(&mut doc, &mut engine, orig);
                let rep_id = add_repeat(&mut doc, g.orig_id, rep, false);
                match add_later_feature(&mut doc, &mut engine, rep_id, feat, edge_pt, g.face_pt, g.face_normal) {
                    Ok(added) => {
                        let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
                        println!("both_faces_repeated\t{label}_{}_{}\t{row}", rep.name(), feat.name());
                    }
                    Err(e) => println!("both_faces_repeated\t{label}_{}_{}\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", rep.name(), feat.name(), sanitize(&e)),
                }
            }
        }
    }

    // 3. Feature Mirror with separate_copies fallback (pocket touching mirror plane x=0: x in [-10, 0] mirrored across x=0!)
    for (label, mode, height, edge_pt, face_pt) in [
        ("pocket_touch_mirror", CombineMode::Cut, -8., [-10., -15., 20.], [-5., -15., 12.]),
        ("boss_touch_mirror", CombineMode::Union, 10., [-10., -15., 20.], [-5., -15., 20.]),
    ] {
        for feat in [FeatureSpec::Chamfer, FeatureSpec::SketchExtrude, FeatureSpec::Hole, FeatureSpec::Shell, FeatureSpec::UpToFace, FeatureSpec::Plane] {
            let mut doc = Document::new();
            let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate_h = if mode == CombineMode::Cut { 20. } else { 10. };
            let plate = doc.extrude(s_plate, plate_h).unwrap();
            let m = build_exact(&mut engine, &doc, plate).unwrap();
            let top = m.face_at([0., 0., plate_h], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            let c = to_local(fr, [-5., -15., plate_h]);
            doc.try_sketch_add(sk, Outline::Rect { center: c, size: [10., 10.] }).unwrap();
            let (orig_id, _) = doc.extrude_on_body(mode, plate, sk, height).unwrap();
            let rep_id = doc.mirror_with_mode(orig_id, Plane3::Yz, 0., true, false).unwrap();
            match add_later_feature(&mut doc, &mut engine, rep_id, feat, edge_pt, face_pt, [0., 0., 1.]) {
                Ok(added) => {
                    let row = run_delete_cycle(&mut engine, &mut doc, rep_id, orig_id, &added, None);
                    println!("feature_mirror_touching\t{label}_{}\t{row}", feat.name());
                }
                Err(e) => println!("feature_mirror_touching\t{label}_{}\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", feat.name(), sanitize(&e)),
            }
        }
    }

    // 4. Attached sketch on PLATE top (no instance 0 on face) converting straight edge of repeated BOSS (instance 0 on edge!)
    for rep in RepeatKindSpec::ALL {
        let mut doc = Document::new();
        let g = make_original(&mut doc, &mut engine, Original::Boss);
        let rep_id = add_repeat(&mut doc, g.orig_id, rep, false);
        let m = build_exact(&mut engine, &doc, rep_id).unwrap();
        let plate_top = m.face_at([40., 40., 10.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(plate_top).unwrap();
        let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, rep_id, name.clone(), grid, plane, (fr.position, fr.rotation)).unwrap();
        let edges = m.project_edges(&name, fr).unwrap();
        // Find projected edge of the original boss (near x=-15, y=-15 in local)
        let target_2d = to_local(fr, [-15., -15., 10.]);
        let boss_edge = edges.iter().find(|e| {
            e.unique && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if {
                let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
                (mid[0] - target_2d[0]).hypot(mid[1] - target_2d[1]) < 1.0
            })
        }).cloned();
        if let Some(edge) = boss_edge {
            let conv = doc.convert_edges(sk, &[edge], true).unwrap()[0];
            let p_c = to_local(fr, [0., -15., 10.]);
            let _ = doc.try_sketch_add(sk, Outline::Circle { center: p_c, radius: 2. }).unwrap();
            let c_pt = doc.sketch_geometry(sk).unwrap().curves.iter().find_map(|r| r.1.center()).unwrap();
            doc.sketch_constrain(sk, Constraint::DistanceToLine(c_pt, conv, 15.)).unwrap();
            let (root, _) = doc.extrude_on_body(CombineMode::Union, rep_id, sk, 5.).unwrap();
            let added = AddedFeature { root, holder: sk, is_plane: false, plane_id: None, is_edge: true, pick_pt: [-15., -15., 10.], pick_normal: [0.; 3] };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
            println!("attached_sketch_proj_edge\tboss_{}\t{row}", rep.name());
        } else {
            println!("attached_sketch_proj_edge\tboss_{}\t\t\t\tNOT_BUILT\t\tno boss base edge found\t\t\t\t\t\t\t\t\t\t\t\t", rep.name());
        }
    }

    // 5. Free base-plane sketch projecting straight edge of repeated WholeBody (tests part_reference.rs:165 same_original_surfaces!)
    for rep in RepeatKindSpec::ALL {
        let mut doc = Document::new();
        let g = make_original(&mut doc, &mut engine, Original::WholeBody);
        let rep_id = add_repeat(&mut doc, g.orig_id, rep, true);
        let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        let display = doc.sketch_projection_query(sk, &[rep_id], &HashSet::new(), &HashSet::new()).unwrap();
        let support = engine.build_within(&display, CPU).unwrap();
        let edge = support.sketch_edges.iter().find(|e| {
            e.source == Some(rep_id) && e.unique && e.name.faces.len() == 2
                && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if ((a[0] + b[0]) / 2. + 12.).abs() < 0.5 && ((a[1] + b[1]) / 2. + 15.).abs() < 0.5)
        }).cloned();
        if let Some(edge) = edge {
            let conv = doc.convert_edges(sk, &[edge], true).unwrap()[0];
            let _ = doc.try_sketch_add(sk, Outline::Circle { center: [-5., -15.], radius: 2. }).unwrap();
            let c_pt = doc.sketch_geometry(sk).unwrap().curves.iter().find_map(|r| r.1.center()).unwrap();
            doc.sketch_constrain(sk, Constraint::DistanceToLine(c_pt, conv, 7.)).unwrap();
            let ext = doc.extrude(sk, 5.).unwrap();
            let added = AddedFeature { root: ext, holder: sk, is_plane: false, plane_id: None, is_edge: true, pick_pt: [-12., -15., 20.], pick_normal: [0.; 3] };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
            println!("free_plane_proj_edge\twhole_body_{}\t{row}", rep.name());
        } else {
            println!("free_plane_proj_edge\twhole_body_{}\t\t\t\tNOT_BUILT\t\tno projected edge\t\t\t\t\t\t\t\t\t\t\t\t", rep.name());
        }
    }

    // 6. Hole positioned by two straight edges of the repeated original (on plate top referencing boss edges, and on whole_body top)
    for rep in RepeatKindSpec::ALL {
        // 6a: Hole on plate top (face has NO instance 0) positioned by two straight edges of the boss (edges HAVE instance 0!)
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::Boss);
            let rep_id = add_repeat(&mut doc, g.orig_id, rep, false);
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let entry = FacePick { point: [-5., -5., 10.], normal: [0., 0., 1.] };
            let f = m.face_at(entry.point, entry.normal).unwrap() as usize;
            let face = m.face_name(f).unwrap().clone();
            let hp = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face)).unwrap();
            let e1_pt = [-15., -15., 10.];
            let e2_pt = [-20., -10., 10.];
            let e1 = m.edge_at(e1_pt).and_then(|i| hp.edge_at(i as usize, e1_pt).ok());
            let e2 = m.edge_at(e2_pt).and_then(|i| hp.edge_at(i as usize, e2_pt).ok());
            if let (Some(mut n1), Some(mut n2)) = (e1, e2) {
                n1.set_edge_distance(10.);
                n2.set_edge_distance(5.);
                let (at, fname) = m.anchored_hole_entry(&face, entry).unwrap_or((entry, face));
                let hole = doc.hole(rep_id, 4., Some(5.), at).unwrap();
                doc.set_pick_names(hole, vec![Some(fname), Some(n1), Some(n2)]);
                let added = AddedFeature { root: hole, holder: hole, is_plane: false, plane_id: None, is_edge: true, pick_pt: e1_pt, pick_normal: [0.; 3] };
                let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
                println!("hole_two_edges_on_plate\tboss_{}\t{row}", rep.name());
            } else {
                println!("hole_two_edges_on_plate\tboss_{}\t\t\t\tNOT_BUILT\t\tno boss edges for hole\t\t\t\t\t\t\t\t\t\t\t\t", rep.name());
            }
        }
        // 6b: Hole on whole_body top positioned by two straight edges of whole_body
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::WholeBody);
            let rep_id = add_repeat(&mut doc, g.orig_id, rep, true);
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let entry = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
            let f = m.face_at(entry.point, entry.normal).unwrap() as usize;
            let face = m.face_name(f).unwrap().clone();
            let hp = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face)).unwrap();
            let e1_pt = [-12., -15., 20.];
            let e2_pt = [-20., -7., 20.];
            let e1 = m.edge_at(e1_pt).and_then(|i| hp.edge_at(i as usize, e1_pt).ok());
            let e2 = m.edge_at(e2_pt).and_then(|i| hp.edge_at(i as usize, e2_pt).ok());
            if let (Some(n1), Some(n2)) = (e1, e2) {
                let (at, picks) = hp.from_edges(&[n1, n2]).unwrap();
                let hole = doc.hole(rep_id, 4., Some(5.), at).unwrap();
                doc.set_pick_names(hole, picks);
                let added = AddedFeature { root: hole, holder: hole, is_plane: false, plane_id: None, is_edge: false, pick_pt: entry.point, pick_normal: entry.normal };
                let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
                println!("hole_two_edges_on_orig\twhole_body_{}\t{row}", rep.name());
            }
        }
    }

    // 7. Hole on cylinder (RadialHole) on cylindrical boss & cylindrical whole body
    for rep in [RepeatKindSpec::Linear1D, RepeatKindSpec::Mirror] {
        // 7a: Cylindrical boss on plate
        {
            let mut doc = Document::new();
            let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = doc.extrude(s_plate, 10.).unwrap();
            let m = build_exact(&mut engine, &doc, plate).unwrap();
            let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            let c = to_local(fr, [-20., -15., 10.]);
            doc.try_sketch_add(sk, Outline::Circle { center: c, radius: 6. }).unwrap();
            let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 16.).unwrap();
            let rep_id = add_repeat(&mut doc, boss, rep, false);
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let pt = [-26., -15., 18.];
            let n = [-1., 0., 0.];
            let f = m.face_at(pt, n).unwrap();
            let pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).unwrap().unwrap();
            let hole = doc.hole_on_cylinder(rep_id, pick, 3.).unwrap();
            let added = AddedFeature { root: hole, holder: hole, is_plane: false, plane_id: None, is_edge: false, pick_pt: pt, pick_normal: n };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, boss, &added, None);
            println!("radial_hole\tcyl_boss_{}\t{row}", rep.name());
        }
        // 7b: Cylindrical whole body
        {
            let mut doc = Document::new();
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Circle { center: [-20., -15.], radius: 8. }).unwrap();
            let cyl = doc.extrude(s, 20.).unwrap();
            let rep_id = add_repeat(&mut doc, cyl, rep, true);
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let pt = [-28., -15., 10.];
            let n = [-1., 0., 0.];
            let f = m.face_at(pt, n).unwrap();
            let pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).unwrap().unwrap();
            let hole = doc.hole_on_cylinder(rep_id, pick, 3.).unwrap();
            let added = AddedFeature { root: hole, holder: hole, is_plane: false, plane_id: None, is_edge: false, pick_pt: pt, pick_normal: n };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, cyl, &added, None);
            println!("radial_hole\tcyl_whole_body_{}\t{row}", rep.name());
        }
    }

    // 8. Hole at sketch points repeated as feature -> Chamfer on original point's rim
    for rep in [RepeatKindSpec::Linear1D, RepeatKindSpec::Mirror] {
        let mut doc = Document::new();
        let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s_plate, 20.).unwrap();
        let m = build_exact(&mut engine, &doc, plate).unwrap();
        let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(top).unwrap();
        let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        let p1 = to_local(fr, [-25., -15., 20.]);
        let p2 = to_local(fr, [-15., -15., 20.]);
        doc.sketch_add_point(sk, p1, &[]).unwrap();
        doc.sketch_add_point(sk, p2, &[]).unwrap();
        let hole = doc.hole_at_sketch_points(plate, sk, HoleSpec::default(), 6., Some(8.)).unwrap();
        let rep_id = add_repeat(&mut doc, hole, rep, false);
        let edge_pt = [-22., -15., 20.];
        let added = add_later_feature(&mut doc, &mut engine, rep_id, FeatureSpec::Chamfer, edge_pt, [-25., -15., 12.], [0., 0., 1.]).unwrap();
        let row = run_delete_cycle(&mut engine, &mut doc, rep_id, hole, &added, None);
        println!("hole_at_sketch_points\t{}_chamfer\t{row}", rep.name());
    }

    // 9. Second repeat using a picked face/edge/axis of the original
    for rep in [RepeatKindSpec::Linear1D, RepeatKindSpec::Mirror] {
        // 9a: Mirror on face of original WholeBody
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::WholeBody);
            let rep_id = add_repeat(&mut doc, g.orig_id, rep, true);
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let fpt = [-20., -7., 10.];
            let fnm = [0., 1., 0.];
            let f = m.face_at(fpt, fnm).unwrap() as usize;
            let fname = m.face_name(f).unwrap().clone();
            let m2 = doc.mirror_on_face(rep_id, fname).unwrap();
            let added = AddedFeature { root: m2, holder: m2, is_plane: false, plane_id: None, is_edge: false, pick_pt: fpt, pick_normal: fnm };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
            println!("second_repeat_pick\tmirror_on_face_{}\t{row}", rep.name());
        }
        // 9b: Linear Pattern along straight edge of original WholeBody
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::WholeBody);
            let rep_id = add_repeat(&mut doc, g.orig_id, rep, true);
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let ept = [-12., -15., 20.];
            let e = m.edge_at(ept).unwrap();
            let solid = doc.tagged_solid_of(rep_id).unwrap();
            let RepeatReference::AlongEdge { edge, .. } = RepeatReferenceKind::LinearDirection
                .resolve(&m, &solid, MeshHit { part: MeshPart::Edge(e), point: ept, normal: [0.; 3] }, "Whole", None, &|| false)
                .unwrap()
            else { unreachable!() };
            let p2 = doc.pattern_on_edge(rep_id, 30., 2, edge).unwrap();
            let added = AddedFeature { root: p2, holder: p2, is_plane: false, plane_id: None, is_edge: true, pick_pt: ept, pick_normal: [0.; 3] };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
            println!("second_repeat_pick\tpattern_on_edge_{}\t{row}", rep.name());
        }
        // 9c: Circular Pattern about cylinder wall of original Hole (a boss patterned around original hole axis!)
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::Hole);
            let rep_id = add_repeat(&mut doc, g.orig_id, rep, false);
            // Add a small boss beside the original hole, then circular-pattern that boss around the original hole's cylinder wall
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, rep_id, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            let c = to_local(fr, [-20., -5., 20.]);
            doc.try_sketch_add(sk, Outline::Circle { center: c, radius: 2. }).unwrap();
            let (boss, _) = doc.extrude_on_body(CombineMode::Union, rep_id, sk, 5.).unwrap();
            let m2 = build_exact(&mut engine, &doc, boss).unwrap();
            let wpt = [-15., -15., 16.];
            let wn = [-1., 0., 0.];
            let f = m2.face_at(wpt, wn).unwrap() as usize;
            let fname = m2.face_name(f).unwrap().clone();
            let cp = doc.pattern_about_pick(boss, 180., 2, fname).unwrap();
            doc.set_whole_body(cp, false);
            let added = AddedFeature { root: cp, holder: cp, is_plane: false, plane_id: None, is_edge: false, pick_pt: wpt, pick_normal: wn };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
            println!("second_repeat_pick\tpattern_about_hole_wall_{}\t{row}", rep.name());
        }
    }

    // 10. Plate's own face/edge control under feature repeat (should NOT fail!)
    for orig in [Original::Boss, Original::Pocket, Original::Hole] {
        for feat in [FeatureSpec::Chamfer, FeatureSpec::SketchExtrude, FeatureSpec::Hole, FeatureSpec::Shell] {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, orig);
            let rep_id = add_repeat(&mut doc, g.orig_id, RepeatKindSpec::Linear1D, false);
            let plate_z = if orig == Original::Boss { 10. } else { 20. };
            let (fpt, fnm) = if orig == Original::Boss && feat == FeatureSpec::Shell {
                ([35., 35., 0.], [0., 0., -1.])
            } else {
                ([35., 35., plate_z], [0., 0., 1.])
            };
            let added = add_later_feature(&mut doc, &mut engine, rep_id, feat, [50., 0., plate_z], fpt, fnm).unwrap();
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
            println!("plate_own_face\t{}_{}\t{row}", orig.name(), feat.name());
        }
    }

    // 10b. End-trimming Cut whose wall IS outermost so Shell opens it cleanly before removal
    for rep in [RepeatKindSpec::Linear1D, RepeatKindSpec::Mirror] {
        let mut doc = Document::new();
        let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s_plate, 20.).unwrap();
        let m = build_exact(&mut engine, &doc, plate).unwrap();
        let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(top).unwrap();
        let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        // Trim x in [-52, -45], y in [-52, 52] -> creates outermost -X wall at x = -45!
        let c = to_local(fr, [-48.5, 0., 20.]);
        doc.try_sketch_add(sk, Outline::Rect { center: c, size: [7., 104.] }).unwrap();
        let (cut, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -22.).unwrap();
        let rep_id = match rep {
            RepeatKindSpec::Linear1D => {
                // Copy 2 at x in [45, 52] (spacing +97): trims +X end too, leaving -X wall at x=-45 outermost!
                let p = doc.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 97., count: 2 }).unwrap();
                doc.set_whole_body(p, false);
                p
            }
            RepeatKindSpec::Mirror => doc.mirror_with_mode(cut, Plane3::Yz, 0., true, false).unwrap(),
            _ => unreachable!(),
        };
        match add_later_feature(&mut doc, &mut engine, rep_id, FeatureSpec::Shell, [-45., 0., 20.], [-45., 0., 10.], [-1., 0., 0.]) {
            Ok(added) => {
                let row = run_delete_cycle(&mut engine, &mut doc, rep_id, cut, &added, None);
                println!("cut_outermost_shell\t{}_shell\t{row}", rep.name());
            }
            Err(e) => println!("cut_outermost_shell\t{}_shell\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", rep.name(), sanitize(&e)),
        }
    }

    // 11. Whole-body Linear 1D with touching copies (coplanar top face merges via common_surface -> NO instance 0!)
    {
        for (face_kind, fpt, fnm) in [
            ("merged_top_face", [-20., -15., 20.], [0., 0., 1.]),
            ("unmerged_left_side", [-28., -15., 10.], [-1., 0., 0.]),
        ] {
            for feat in [FeatureSpec::SketchExtrude, FeatureSpec::Hole, FeatureSpec::Shell, FeatureSpec::Plane] {
                let mut doc = Document::new();
                let g = make_original(&mut doc, &mut engine, Original::WholeBody); // 16x16 at [-28,-12]
                // Spacing 16.0 -> copies touch along x=-12, top face at z=20 merges across both copies!
                let rep_id = doc.pattern(g.orig_id, PatternKind::Linear { axis: Axis::X, spacing: 16., count: 2 }).unwrap();
                match add_later_feature(&mut doc, &mut engine, rep_id, feat, g.edge_pt, fpt, fnm) {
                    Ok(added) => {
                        let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
                        println!("whole_body_merged\t{face_kind}_{}\t{row}", feat.name());
                    }
                    Err(e) => println!("whole_body_merged\t{face_kind}_{}\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", feat.name(), sanitize(&e)),
                }
            }
        }
    }

    // 12. Rib repeated as a feature -> Chamfer on original Rib edge
    for rep in [RepeatKindSpec::Linear1D, RepeatKindSpec::Mirror] {
        let mut doc = Document::new();
        let s_plate = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s_plate, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s_plate, 10.).unwrap();
        // Add a vertical wall on the plate so the rib has two faces to span, or a tent rib on XY?
        // Actually a tent rib on Plane::Xz at y = -15 spanning x in [-26, -14], z from 10 to 16!
        let sk = doc.add_sketch_placed(Plane::Xz, [0., -15., 0.], [0.; 3]).unwrap();
        let m_sk = build_exact(&mut engine, &doc, plate).unwrap();
        let _ = m_sk;
        // On Plane::Xz, u = [1,0,0], v = [0,0,-1], normal = [0,1,0]. So world z = -v!
        doc.sketch_add_path(sk, [-26., -10.], &[Segment::Line { to: [-20., -16.] }, Segment::Line { to: [-14., -10.] }], &[]).unwrap();
        let kind = Kind::Rib { source: plate, sketch: sk, thickness: 2., flipped: false };
        let rib_id = doc.commit_built_section(doc.revision(), &kind).unwrap();
        let rep_id = add_repeat(&mut doc, rib_id, rep, false);
        let m = build_exact(&mut engine, &doc, rep_id).unwrap();
        // Top ridge of original rib is at (-20, -15, 16), slanted edge around (-23, -14, 13)
        let ept = [-23., -14., 13.];
        match add_later_feature(&mut doc, &mut engine, rep_id, FeatureSpec::Chamfer, ept, [-20., -14., 12.], [0., 1., 0.]) {
            Ok(added) => {
                let row = run_delete_cycle(&mut engine, &mut doc, rep_id, rib_id, &added, None);
                println!("rib_feature\t{}_chamfer\t{row}", rep.name());
            }
            Err(e) => println!("rib_feature\t{}_chamfer\t\t\t\tNOT_BUILT\t\t{}\t\t\t\t\t\t\t\t\t\t\t\t", rep.name(), sanitize(&e)),
        }
    }

    // 13. Plane on original face WITH consumer (Sketch on Plane + Extrude), evaluated via build_history
    for orig in Original::ALL {
        let whole = orig.whole_body_default();
        for rep in RepeatKindSpec::ALL {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, orig);
            let rep_id = add_repeat(&mut doc, g.orig_id, rep, whole);
            let m = build_exact(&mut engine, &doc, rep_id).unwrap();
            let f = m.face_at(g.face_pt, g.face_normal).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(f).unwrap();
            let pid = doc.add_reference_plane(
                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: rep_id, grid, plane }), offset: 5. },
                vec![name],
            ).unwrap();
            let sk = doc.add_sketch_on_plane(pid).unwrap();
            doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
            let ext = doc.extrude(sk, 3.).unwrap();
            let added = AddedFeature { root: ext, holder: pid, is_plane: false, plane_id: None, is_edge: false, pick_pt: g.face_pt, pick_normal: g.face_normal };
            let row = run_delete_cycle(&mut engine, &mut doc, rep_id, g.orig_id, &added, None);
            println!("plane_with_consumer\t{}_{}\t{row}", orig.name(), rep.name());
        }
    }

    println!("===EXTRA_TABLE_END===");
}

#[test]
fn probe_neighbours() {
    let mut engine = MeshEngine::new();
    println!("===NEIGHBOURS_TABLE_BEGIN===");
    println!("neighbour\toriginal\trepeat\tfeature\tplan_asks\tplan_built_on\tbefore_ok\tafter_ok\tafter_err\tundo_ok\tredo_ok\treopen_ok\treopen_err\tsaved_before\tsaved_after\tbody_after");

    for orig in Original::ALL {
        let whole = orig.whole_body_default();
        for rep in RepeatKindSpec::ALL {
            for feat in FeatureSpec::ALL {
                // N1: Suppress repeat instead of removing
                {
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    let rep_id = add_repeat(&mut doc, g.orig_id, rep, whole);
                    if let Ok(added) = add_later_feature(&mut doc, &mut engine, rep_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
                        let before = eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id);
                        let saved_before = item_pick_names_json(&doc, added.holder);
                        let items_before = doc.items().to_vec();
                        assert!(doc.set_suppressed(rep_id, true));
                        let saved_after = item_pick_names_json(&doc, added.holder);
                        let items_after = doc.items().to_vec();
                        let after = eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id);
                        let body_after = body_pick_at(&mut engine, &doc, rep_id, added.is_edge, added.pick_pt, added.pick_normal);
                        let undo_ok = doc.undo() && doc.items() == items_before.as_slice()
                            && eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id).ok == before.ok;
                        let redo_ok = doc.redo() && doc.items() == items_after.as_slice()
                            && eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id).failed_rows == after.failed_rows;
                        let reopened = Document::from_json(&doc.to_json()).unwrap();
                        let re = eval_doc(&mut engine, &reopened, added.root, added.is_plane, added.plane_id);
                        let reopen_ok = re.ok == after.ok && re.failed_rows == after.failed_rows;
                        println!(
                            "suppress\t{}\t{}\t{}\t-\t-\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            orig.name(), rep.name(), feat.name(),
                            if before.ok { "OK" } else { "FAIL" },
                            if after.ok { "OK" } else { "FAIL" },
                            sanitize(&after.failed_rows),
                            undo_ok, redo_ok, reopen_ok,
                            sanitize(&re.failed_rows),
                            saved_before, saved_after, body_after,
                        );
                    }
                }

                // N2a: Remove repeat together with an unrelated finish on the SAME part (Fillet on far edge)
                // Only run on Linear1D and Mirror for brevity? No, fast enough for all 4x4x7 or let's run on all 4x4x7!
                {
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    let rep_id = add_repeat(&mut doc, g.orig_id, rep, whole);
                    let m = build_exact(&mut engine, &doc, rep_id).unwrap();
                    let fe = m.edge_at(g.far_edge_pt).unwrap() as usize;
                    let fname = m.edge_name_at(fe, g.far_edge_pt).unwrap();
                    let unrelated = doc.fillet(rep_id, 1.0, vec![g.far_edge_pt]).unwrap();
                    doc.set_pick_names(unrelated, vec![Some(fname)]);
                    if let Ok(added) = add_later_feature(&mut doc, &mut engine, unrelated, feat, g.edge_pt, g.face_pt, g.face_normal) {
                        let before = eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id);
                        let plan = doc.delete_plan(&[rep_id, unrelated], &HashSet::new()).unwrap();
                        let built_on: Vec<_> = plan.built_on.iter().map(|&id| doc.item(id).unwrap().name.clone()).collect();
                        let saved_before = item_pick_names_json(&doc, added.holder);
                        let items_before = doc.items().to_vec();
                        doc.delete_rows(&[rep_id, unrelated], &HashSet::new()).unwrap();
                        let saved_after = item_pick_names_json(&doc, added.holder);
                        let items_after = doc.items().to_vec();
                        let after_root = if added.is_plane { g.orig_id } else { added.root };
                        let after = eval_doc(&mut engine, &doc, after_root, added.is_plane, added.plane_id);
                        let body_after = body_pick_at(&mut engine, &doc, g.orig_id, added.is_edge, added.pick_pt, added.pick_normal);
                        let undo_ok = doc.undo() && doc.items() == items_before.as_slice()
                            && eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id).ok == before.ok;
                        let redo_ok = doc.redo() && doc.items() == items_after.as_slice()
                            && eval_doc(&mut engine, &doc, after_root, added.is_plane, added.plane_id).failed_rows == after.failed_rows;
                        let reopened = Document::from_json(&doc.to_json()).unwrap();
                        let re = eval_doc(&mut engine, &reopened, after_root, added.is_plane, added.plane_id);
                        let reopen_ok = re.ok == after.ok && re.failed_rows == after.failed_rows;
                        println!(
                            "with_unrelated_fillet\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            orig.name(), rep.name(), feat.name(),
                            plan.asks(), built_on.join(","),
                            if before.ok { "OK" } else { "FAIL" },
                            if after.ok { "OK" } else { "FAIL" },
                            sanitize(&after.failed_rows),
                            undo_ok, redo_ok, reopen_ok,
                            sanitize(&re.failed_rows),
                            saved_before, saved_after, body_after,
                        );
                    }
                }

                // N2b: Remove repeat together with an unrelated Box (separate root)
                if matches!(rep, RepeatKindSpec::Linear1D | RepeatKindSpec::Mirror) {
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    let rep_id = add_repeat(&mut doc, g.orig_id, rep, whole);
                    let other_box = doc.add(ShapeKind::Box);
                    doc.set_position(other_box, [200., 200., 0.]);
                    if let Ok(added) = add_later_feature(&mut doc, &mut engine, rep_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
                        let before = eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id);
                        let plan = doc.delete_plan(&[rep_id, other_box], &HashSet::new()).unwrap();
                        let built_on: Vec<_> = plan.built_on.iter().map(|&id| doc.item(id).unwrap().name.clone()).collect();
                        let saved_before = item_pick_names_json(&doc, added.holder);
                        let items_before = doc.items().to_vec();
                        doc.delete_rows(&[rep_id, other_box], &HashSet::new()).unwrap();
                        let saved_after = item_pick_names_json(&doc, added.holder);
                        let items_after = doc.items().to_vec();
                        let after_root = if added.is_plane { g.orig_id } else { added.root };
                        let after = eval_doc(&mut engine, &doc, after_root, added.is_plane, added.plane_id);
                        let body_after = body_pick_at(&mut engine, &doc, g.orig_id, added.is_edge, added.pick_pt, added.pick_normal);
                        let undo_ok = doc.undo() && doc.items() == items_before.as_slice()
                            && eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id).ok == before.ok;
                        let redo_ok = doc.redo() && doc.items() == items_after.as_slice()
                            && eval_doc(&mut engine, &doc, after_root, added.is_plane, added.plane_id).failed_rows == after.failed_rows;
                        let reopened = Document::from_json(&doc.to_json()).unwrap();
                        let re = eval_doc(&mut engine, &reopened, after_root, added.is_plane, added.plane_id);
                        let reopen_ok = re.ok == after.ok && re.failed_rows == after.failed_rows;
                        println!(
                            "with_unrelated_part\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            orig.name(), rep.name(), feat.name(),
                            plan.asks(), built_on.join(","),
                            if before.ok { "OK" } else { "FAIL" },
                            if after.ok { "OK" } else { "FAIL" },
                            sanitize(&after.failed_rows),
                            undo_ok, redo_ok, reopen_ok,
                            sanitize(&re.failed_rows),
                            saved_before, saved_after, body_after,
                        );
                    }
                }
            }
        }
    }

    // N3: Chained repeats: Mirror (across Y=0, Plane3::Xz, offset=0) of Linear Pattern 1D (along X, spacing 30, count 2)
    // Original at (-20,-15); Linear copies at (-20,-15) and (+10,-15); Mirror across Y=0 puts copies at (-20,+15) and (+10,+15).
    for orig in Original::ALL {
        let whole = orig.whole_body_default();
        for feat in FeatureSpec::ALL {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, orig);
            let pat_id = add_repeat(&mut doc, g.orig_id, RepeatKindSpec::Linear1D, whole);
            let mir_id = doc.mirror_with_mode(pat_id, Plane3::Xz, 0., true, whole).unwrap();
            if let Ok(added) = add_later_feature(&mut doc, &mut engine, mir_id, feat, g.edge_pt, g.face_pt, g.face_normal) {
                let before = eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id);
                let plan = doc.delete_plan(&[mir_id], &HashSet::new()).unwrap();
                let built_on: Vec<_> = plan.built_on.iter().map(|&id| doc.item(id).unwrap().name.clone()).collect();
                let saved_before = item_pick_names_json(&doc, added.holder);
                let items_before = doc.items().to_vec();
                // Also record inner refusal before removing outer (only once per original+feature)
                let inner_refusal = doc.build_snapshot().delete_rows(&[pat_id], &HashSet::new()).err().unwrap_or_else(|| "ALLOWED".into());
                doc.delete_rows(&[mir_id], &HashSet::new()).unwrap();
                let saved_after = item_pick_names_json(&doc, added.holder);
                let items_after = doc.items().to_vec();
                let after_root = if added.is_plane { pat_id } else { added.root };
                let after = eval_doc(&mut engine, &doc, after_root, added.is_plane, added.plane_id);
                let body_after = body_pick_at(&mut engine, &doc, pat_id, added.is_edge, added.pick_pt, added.pick_normal);
                let undo_ok = doc.undo() && doc.items() == items_before.as_slice()
                    && eval_doc(&mut engine, &doc, added.root, added.is_plane, added.plane_id).ok == before.ok;
                let redo_ok = doc.redo() && doc.items() == items_after.as_slice()
                    && eval_doc(&mut engine, &doc, after_root, added.is_plane, added.plane_id).failed_rows == after.failed_rows;
                let reopened = Document::from_json(&doc.to_json()).unwrap();
                let re = eval_doc(&mut engine, &reopened, after_root, added.is_plane, added.plane_id);
                let reopen_ok = re.ok == after.ok && re.failed_rows == after.failed_rows;
                println!(
                    "chained_mirror_of_linear1d_remove_outer\t{}\tmirror(linear_1d)\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{} [inner_del={}]",
                    orig.name(), feat.name(),
                    plan.asks(), built_on.join(","),
                    if before.ok { "OK" } else { "FAIL" },
                    if after.ok { "OK" } else { "FAIL" },
                    sanitize(&after.failed_rows),
                    undo_ok, redo_ok, reopen_ok,
                    sanitize(&re.failed_rows),
                    saved_before, saved_after, body_after,
                    sanitize(&inner_refusal),
                );
            }
        }
    }

    println!("===NEIGHBOURS_TABLE_END===");
}
