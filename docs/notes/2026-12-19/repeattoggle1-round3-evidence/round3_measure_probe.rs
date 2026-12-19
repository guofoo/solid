//! Temporary measurement probe for repeattoggle1 round 3 (decision N-525, Law R(f)).
//! Writes `round3_off_head.tsv` or `round3_off_fixed.tsv` according to `ROUND3_MODE`.

use solid_engine::{FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, P3};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind,
    PlaneFace, PlaneSupport, ReferencePlane,
};
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::fs;
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const Z: P3 = [0., 0., 1.];
const REPORT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1";

fn strip_next_id(s: &str) -> String {
    s.lines()
        .filter(|l| !l.trim_start().starts_with("\"next_id\":"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let solid = doc.tagged_solid_of(id).expect("solid");
    let m = engine.build_within(&solid, CPU).expect("build");
    assert!(m.exact, "not exact for {id}");
    m
}

fn eval_doc(
    engine: &mut MeshEngine,
    doc: &Document,
    root: ItemId,
    plane_id: Option<ItemId>,
) -> (bool, Option<Arc<Mesh>>, String) {
    let hb = doc.build_history(root, engine, &|| false).expect("history");
    let mut errs: Vec<(u64, String)> = hb
        .rows
        .iter()
        .filter_map(|(&id, r)| r.reason().map(|s| (id, s.to_string())))
        .collect();
    if let Some(pid) = plane_id {
        if let Some(q) = doc.reference_plane_query(pid) {
            match engine.build_within(&q, CPU) {
                Ok(pm) => {
                    if let Some(se) = pm.sketch_error.as_ref() {
                        errs.push((pid, se.message.clone()));
                    }
                }
                Err(e) => errs.push((pid, e.message)),
            }
        }
    }
    errs.sort_by_key(|(id, _)| *id);
    let ok = errs.is_empty();
    let mesh = hb.rows.get(&root).and_then(|r| r.mesh.clone());
    let msg = errs
        .into_iter()
        .map(|(id, s)| format!("{id}:{s}"))
        .collect::<Vec<_>>()
        .join(" || ");
    (ok, mesh, msg)
}

fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [
        pt[0] - fr.position[0],
        pt[1] - fr.position[1],
        pt[2] - fr.position[2],
    ];
    [
        d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
        d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
    ]
}

fn mesh_signature(m: &Mesh) -> (f64, [f64; 3], Option<[P3; 2]>) {
    (m.volume, m.centre, m.exact_bounds)
}

fn sig_eq(a: &(f64, [f64; 3], Option<[P3; 2]>), b: &(f64, [f64; 3], Option<[P3; 2]>)) -> bool {
    if (a.0 - b.0).abs() > 1e-4 {
        return false;
    }
    if (0..3).any(|i| (a.1[i] - b.1[i]).abs() > 1e-3) {
        return false;
    }
    match (a.2, b.2) {
        (Some(ba), Some(bb)) => {
            (0..2).all(|k| (0..3).all(|i| (ba[k][i] - bb[k][i]).abs() <= 1e-3))
        }
        (None, None) => true,
        _ => false,
    }
}

/// Ray-cast Z section height at `(x, y)` on mesh triangles (same method as review-cg2).
fn top_z_at(m: &Mesh, x: f64, y: f64) -> f64 {
    let mut best = -1000.0_f64;
    for (_, tri) in m.face_triangles() {
        let [a, b, c] = tri;
        let det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if det.abs() < 1e-12 {
            continue;
        }
        let u = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / det;
        let v = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / det;
        if u >= -1e-9 && v >= -1e-9 && u + v <= 1.0 + 1e-9 {
            let z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]);
            if z > best {
                best = z;
            }
        }
    }
    best
}

fn attach_sketch(
    d: &mut Document,
    b: ItemId,
    m: &Mesh,
    p: P3,
    edge: Option<P3>,
) -> (ItemId, [f64; 2]) {
    let (n, g, pl) = m.sketch_support(m.face_at(p, Z).unwrap() as usize).unwrap();
    let f = m.resolve_sketch_plane(&n, &g, pl).unwrap();
    let s = d.add_sketch(pl);
    d.attach_sketch(s, b, n.clone(), g, pl, (f.position, f.rotation))
        .unwrap();
    if let Some(q) = edge {
        let en = m.edge_name_at(m.edge_at(q).unwrap() as usize, q).unwrap();
        let proj = m
            .project_edges(&n, f)
            .unwrap()
            .into_iter()
            .find(|k| k.unique && k.name.faces == en.faces && k.name.ends == en.ends)
            .unwrap();
        d.convert_edges(s, &[proj], true).unwrap();
    }
    (s, to_local(f, p))
}

fn add_later(d: &mut Document, b: ItemId, m: &Mesh, k: &str, p: P3, q: P3) -> (ItemId, Option<ItemId>) {
    let n = m
        .face_name(m.face_at(p, Z).unwrap() as usize)
        .unwrap()
        .clone();
    match k {
        "Chamfer" | "Fillet" => {
            let en = m.edge_name_at(m.edge_at(q).unwrap() as usize, q).unwrap();
            let r = if k == "Chamfer" {
                d.chamfer(b, 0.5, vec![q])
            } else {
                d.fillet(b, 0.5, vec![q])
            }
            .unwrap();
            d.set_pick_names(r, vec![Some(en)]);
            (r, None)
        }
        "HoleFace" => {
            let at = FacePick { point: p, normal: Z };
            let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let r = d.hole(b, 3., Some(4.), at).unwrap();
            d.set_pick_names(r, vec![Some(n)]);
            (r, None)
        }
        "SketchFaceExtrude" | "Project" => {
            let (s, c) = attach_sketch(d, b, m, p, (k == "Project").then_some(q));
            d.try_sketch_add(s, Outline::Circle { center: c, radius: 1.5 })
                .unwrap();
            (d.extrude_on_body(CombineMode::Union, b, s, 3.).unwrap().0, None)
        }
        "UpToFace" => {
            let s = d
                .add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3])
                .unwrap();
            d.try_sketch_add(
                s,
                Outline::Circle {
                    center: [p[0], p[1]],
                    radius: 1.5,
                },
            )
            .unwrap();
            let r = d.extrude_on_body(CombineMode::Cut, b, s, 5.).unwrap().0;
            d.set_extrusion_end(r, ExtrusionEnd::UpToFace, Some(n))
                .unwrap();
            (r, None)
        }
        "ShellOpen" => {
            let r = d
                .shell(b, 1.0, Some(FacePick { point: p, normal: Z }))
                .unwrap();
            d.set_pick_names(r, vec![Some(n)]);
            (r, None)
        }
        "PlaneAboveFinish" => {
            let (pn, grid, plane) = m.sketch_support(m.face_at(p, Z).unwrap() as usize).unwrap();
            let pid = d
                .add_reference_plane(
                    ReferencePlane {
                        support: PlaneSupport::Face(PlaneFace { target: b, grid, plane }),
                        offset: 5.,
                    },
                    vec![pn],
                )
                .unwrap();
            let s = d.add_sketch_on_plane(pid).unwrap();
            d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 2. })
                .unwrap();
            (d.extrude(s, 3.).unwrap(), Some(pid))
        }
        _ => panic!("unknown later {k}"),
    }
}

fn boss_stock(e: &mut MeshEngine) -> (Document, ItemId, ItemId, ItemId) {
    // Same as review-cg2: 100x100x10 plate + 12x8x8 boss at (-23, -14)
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(
        s,
        Outline::Rect {
            center: [0., 0.],
            size: [100., 100.],
        },
    )
    .unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    let m = build_exact(e, &d, plate);
    let (s2, pt) = attach_sketch(&mut d, plate, &m, [-23., -14., 10.], None);
    d.try_sketch_add(
        s2,
        Outline::Rect {
            center: pt,
            size: [12., 8.],
        },
    )
    .unwrap();
    let (u, boss_ext) = d.extrude_on_body(CombineMode::Union, plate, s2, 8.).unwrap();
    (d, plate, boss_ext, u)
}

#[derive(Clone, Copy, Debug)]
enum OffMode {
    Suppressed,
    RolledBack,
}

impl OffMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Suppressed => "suppressed",
            Self::RolledBack => "rolled_back",
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Change {
    WholeOnToOff,
    WholeOffToOn,
    WholeOnOffOn,
    WholeOffOnOff,
    KeepOnToOff,
    KeepOffToOn,
    InsertWhileOff,
    RemoveAlone,
}

impl Change {
    fn as_str(self) -> &'static str {
        match self {
            Self::WholeOnToOff => "whole_on_to_off",
            Self::WholeOffToOn => "whole_off_to_on",
            Self::WholeOnOffOn => "whole_on_off_on",
            Self::WholeOffOnOff => "whole_off_on_off",
            Self::KeepOnToOff => "keep_on_to_off",
            Self::KeepOffToOn => "keep_off_to_on",
            Self::InsertWhileOff => "insert_while_off",
            Self::RemoveAlone => "remove_alone",
        }
    }
}

struct RowOut {
    group: String,
    doc_name: String,
    row_off_kind: String,
    off_mode: String,
    change: String,
    bytes_eq_ctrl: bool,
    undo_1step_ok: bool,
    ctrl_built: bool,
    actual_built: bool,
    ctrl_vol: String,
    actual_vol: String,
    vol_eq_ctrl: bool,
    place_eq_ctrl: bool,
    main_vol: String,
    main_match: String,
    reason: String,
}

fn set_mirror_keep(d: &mut Document, w: ItemId, keep: bool) -> bool {
    match d.item(w).map(|i| &i.kind) {
        Some(&Kind::Mirror { plane, offset, .. }) => d.set_mirror(w, plane, offset, keep),
        _ => false,
    }
}

/// Apply a single change step and check 1-step Undo + Redo immediately while in the off-state.
fn apply_change_and_check_undo(
    d: &mut Document,
    w: ItemId,
    change: Change,
    strict_next_id: bool,
) -> (bool, bool) {
    let apply_one = |doc: &mut Document, step: &str| -> bool {
        match step {
            "whole_false" => doc.set_whole_body(w, false),
            "whole_true" => doc.set_whole_body(w, true),
            "keep_false" => set_mirror_keep(doc, w, false),
            "keep_true" => set_mirror_keep(doc, w, true),
            "remove_alone" => doc.delete_unasked(&[w], &HashSet::new()).is_ok(),
            _ => false,
        }
    };
    let steps: &[&str] = match change {
        Change::WholeOnToOff => &["whole_false"],
        Change::WholeOffToOn => &["whole_true"],
        Change::WholeOnOffOn => &["whole_false", "whole_true"],
        Change::WholeOffOnOff => &["whole_true", "whole_false"],
        Change::KeepOnToOff => &["keep_false"],
        Change::KeepOffToOn => &["keep_true"],
        Change::RemoveAlone => &["remove_alone"],
        Change::InsertWhileOff => unreachable!(),
    };
    let mut undo_ok = true;
    for &step in steps {
        let before = d.to_json();
        if !apply_one(d, step) {
            return (false, false);
        }
        let after = d.to_json();
        if !d.undo() {
            undo_ok = false;
        } else {
            let after_undo = d.to_json();
            let same = if strict_next_id {
                after_undo == before
            } else {
                strip_next_id(&after_undo) == strip_next_id(&before)
            };
            if !same {
                undo_ok = false;
            }
            if !d.redo() || d.to_json() != after {
                undo_ok = false;
            }
        }
    }
    (true, undo_ok)
}

fn load_main_pause_table() -> HashMap<String, (bool, f64)> {
    let mut out = HashMap::new();
    let path = format!("{REPORT_DIR}/review-cg2/review2-pause.tsv");
    let text = fs::read_to_string(&path).expect("read review2-pause.tsv");
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 4 {
            let key = cols[0].to_string();
            let built = cols[2] == "True";
            let vol = cols[3].parse::<f64>().unwrap_or(f64::NAN);
            out.insert(key, (built, vol));
        }
    }
    out
}

fn measure_cell(
    engine: &mut MeshEngine,
    group: &str,
    doc_name: &str,
    base_json: &str,
    wrapper: ItemId,
    root: ItemId,
    plane_id: Option<ItemId>,
    row_off_kind: &str,
    row_off_id: ItemId,
    off_mode: OffMode,
    change: Change,
    do_build: bool,
    main_expected: Option<(bool, f64)>,
) -> Option<RowOut> {
    // 1. Control: apply change with nothing off.
    let mut ctrl = Document::from_json(base_json).unwrap();
    let strict_id = !matches!(change, Change::RemoveAlone | Change::InsertWhileOff);
    let (ok_c, _) = apply_change_and_check_undo(&mut ctrl, wrapper, change, strict_id);
    if !ok_c {
        return None;
    }
    let ctrl_json = ctrl.to_json();

    // 2. Experiment: turn row off, apply change (checking 1-step Undo), turn row back on.
    let mut doc = Document::from_json(base_json).unwrap();
    match off_mode {
        OffMode::Suppressed => {
            if !doc.set_suppressed(row_off_id, true) {
                return None;
            }
        }
        OffMode::RolledBack => {
            // Compute rolled_back_rows (the UI's rollback state): Document holds all items unchanged.
            let _rolled = doc.rolled_back_rows(row_off_id);
        }
    }
    let (ok_e, undo_1step_ok) = apply_change_and_check_undo(&mut doc, wrapper, change, strict_id);
    if !ok_e {
        return None;
    }
    match off_mode {
        OffMode::Suppressed => {
            // If the repeat itself was removed alone while suppressed, it is no longer in `doc`.
            if doc.item(row_off_id).is_some() {
                assert!(doc.set_suppressed(row_off_id, false));
            }
        }
        OffMode::RolledBack => {
            // Roll forward: view state cleared, document unchanged.
        }
    }
    let actual_json = doc.to_json();
    let bytes_eq_ctrl = actual_json == ctrl_json;

    // Build if requested OR if bytes diverged!
    let (ctrl_built, actual_built, ctrl_vol, actual_vol, vol_eq_ctrl, place_eq_ctrl, reason) =
        if do_build || !bytes_eq_ctrl {
            let (cb, cm, _cr) = eval_doc(engine, &ctrl, root, plane_id);
            let (ab, am, ar) = if bytes_eq_ctrl {
                (cb, cm.clone(), _cr)
            } else {
                eval_doc(engine, &doc, root, plane_id)
            };
            let cv = cm
                .as_ref()
                .map(|m| format!("{:.6}", m.volume))
                .unwrap_or_default();
            let av = am
                .as_ref()
                .map(|m| format!("{:.6}", m.volume))
                .unwrap_or_default();
            let (veq, peq) = match (&cm, &am) {
                (Some(mc), Some(ma)) => {
                    let sc = mesh_signature(mc);
                    let sa = mesh_signature(ma);
                    ((sc.0 - sa.0).abs() <= 1e-4, sig_eq(&sc, &sa))
                }
                (None, None) => (true, true),
                _ => (false, false),
            };
            (cb, ab, cv, av, veq, peq, ar)
        } else {
            // Identical bytes -> mathematically guaranteed identical build/vol/place.
            (
                true,
                true,
                "same_as_ctrl".into(),
                "same_as_ctrl".into(),
                true,
                true,
                String::new(),
            )
        };

    let (main_vol, main_match) = match main_expected {
        Some((mb, mv)) => {
            let mvs = format!("{mv:.6}");
            let matched = if !mb {
                "main_failed".into()
            } else if actual_vol == "same_as_ctrl" {
                "same_as_ctrl".into()
            } else {
                match actual_vol.parse::<f64>() {
                    Ok(av) => format!("{}", actual_built && (av - mv).abs() <= 2e-2),
                    Err(_) => "false".into(),
                }
            };
            (mvs, matched)
        }
        None => (String::new(), String::new()),
    };

    Some(RowOut {
        group: group.to_string(),
        doc_name: doc_name.to_string(),
        row_off_kind: row_off_kind.to_string(),
        off_mode: off_mode.as_str().to_string(),
        change: change.as_str().to_string(),
        bytes_eq_ctrl,
        undo_1step_ok,
        ctrl_built,
        actual_built,
        ctrl_vol,
        actual_vol,
        vol_eq_ctrl,
        place_eq_ctrl,
        main_vol,
        main_match,
        reason,
    })
}

fn measure_insert_while_off(
    engine: &mut MeshEngine,
    group: &str,
    doc_name: &str,
    pre_insert_json: &str,
    body: ItemId,
    root: ItemId,
    plane_id: Option<ItemId>,
    row_off_kind: &str,
    row_off_id: Option<ItemId>, // None means "the newly inserted repeat itself"
    off_mode: OffMode,
    make_repeat: impl Fn(&mut Document, ItemId) -> Option<ItemId>,
) -> Option<RowOut> {
    // 1. Control: wrap_body with nothing off.
    let mut ctrl = Document::from_json(pre_insert_json).unwrap();
    let _wc = ctrl.wrap_body(body, |d| make_repeat(d, body))?;
    let ctrl_json = ctrl.to_json();

    // 2. Experiment: suppress/rollback row, wrap_body, check 1-step Undo, resume.
    let mut doc = Document::from_json(pre_insert_json).unwrap();
    if let Some(off_id) = row_off_id {
        match off_mode {
            OffMode::Suppressed => {
                if !doc.set_suppressed(off_id, true) {
                    return None;
                }
            }
            OffMode::RolledBack => {
                let _rolled = doc.rolled_back_rows(off_id);
            }
        }
    }
    let before = doc.to_json();
    let w = if row_off_id.is_none() && matches!(off_mode, OffMode::Suppressed) {
        // Insert the repeat itself suppressed inside wrap_body!
        doc.wrap_body(body, |d| {
            let id = make_repeat(d, body)?;
            d.set_suppressed(id, true);
            Some(id)
        })?
    } else {
        doc.wrap_body(body, |d| make_repeat(d, body))?
    };
    let after = doc.to_json();
    let mut undo_1step_ok = true;
    if !doc.undo() {
        undo_1step_ok = false;
    } else if strip_next_id(&doc.to_json()) != strip_next_id(&before) {
        undo_1step_ok = false;
    } else if !doc.redo() || doc.to_json() != after {
        undo_1step_ok = false;
    }
    match off_mode {
        OffMode::Suppressed => {
            let resume_id = row_off_id.unwrap_or(w);
            assert!(doc.set_suppressed(resume_id, false));
        }
        OffMode::RolledBack => {}
    }
    let actual_json = doc.to_json();
    let bytes_eq_ctrl = actual_json == ctrl_json;
    let (cb, cm, cr) = eval_doc(engine, &ctrl, root, plane_id);
    let (ab, am, ar) = if bytes_eq_ctrl {
        (cb, cm.clone(), cr)
    } else {
        eval_doc(engine, &doc, root, plane_id)
    };
    let cv = cm
        .as_ref()
        .map(|m| format!("{:.6}", m.volume))
        .unwrap_or_default();
    let av = am
        .as_ref()
        .map(|m| format!("{:.6}", m.volume))
        .unwrap_or_default();
    let (veq, peq) = match (&cm, &am) {
        (Some(mc), Some(ma)) => {
            let sc = mesh_signature(mc);
            let sa = mesh_signature(ma);
            ((sc.0 - sa.0).abs() <= 1e-4, sig_eq(&sc, &sa))
        }
        (None, None) => (true, true),
        _ => (false, false),
    };
    Some(RowOut {
        group: group.to_string(),
        doc_name: doc_name.to_string(),
        row_off_kind: row_off_kind.to_string(),
        off_mode: off_mode.as_str().to_string(),
        change: Change::InsertWhileOff.as_str().to_string(),
        bytes_eq_ctrl,
        undo_1step_ok,
        ctrl_built: cb,
        actual_built: ab,
        ctrl_vol: cv,
        actual_vol: av,
        vol_eq_ctrl: veq,
        place_eq_ctrl: peq,
        main_vol: String::new(),
        main_match: String::new(),
        reason: ar,
    })
}

fn create_cg_repeat(d: &mut Document, b: ItemId, which: &str, whole: bool) -> ItemId {
    match which {
        "line23" => {
            let p = d
                .pattern(
                    b,
                    PatternKind::Linear {
                        axis: Axis::X,
                        spacing: 23.,
                        count: 3,
                    },
                )
                .unwrap();
            if d.item(p).unwrap().kind.whole_body() != Some(whole) {
                d.set_whole_body(p, whole);
            }
            p
        }
        "linear" => {
            let p = d
                .pattern(
                    b,
                    PatternKind::Linear {
                        axis: Axis::X,
                        spacing: 116.,
                        count: 2,
                    },
                )
                .unwrap();
            if d.item(p).unwrap().kind.whole_body() != Some(whole) {
                d.set_whole_body(p, whole);
            }
            p
        }
        "grid" => {
            let p = d
                .pattern(
                    b,
                    PatternKind::LinearGrid {
                        axis: Some(Axis::X),
                        spacing: 116.,
                        count: 2,
                        second: PatternDirection {
                            axis: Axis::Y,
                            spacing: 111.,
                            count: 2,
                        },
                    },
                )
                .unwrap();
            if d.item(p).unwrap().kind.whole_body() != Some(whole) {
                d.set_whole_body(p, whole);
            }
            p
        }
        "circle" => {
            let p = d
                .pattern(
                    b,
                    PatternKind::Circular {
                        axis: Axis::Z,
                        center: [58., 0., 0.],
                        angle: 180.,
                        count: 2,
                    },
                )
                .unwrap();
            if d.item(p).unwrap().kind.whole_body() != Some(whole) {
                d.set_whole_body(p, whole);
            }
            p
        }
        "mirror0" => d.mirror_with_mode(b, Plane3::Yz, 0., true, whole).unwrap(),
        "mirror" => d.mirror_with_mode(b, Plane3::Yz, 65., true, whole).unwrap(),
        _ => panic!("unknown {which}"),
    }
}

#[test]
fn measure_round3_off_table() {
    let mode = std::env::var("ROUND3_MODE").unwrap_or_else(|_| "head".into());
    let mut engine = MeshEngine::new();
    let main_pause = load_main_pause_table();
    let mut rows: Vec<RowOut> = Vec::new();

    // =========================================================================
    // GROUP 1: Reviewer's two named replays (seedhole + pause-pre-line23)
    // =========================================================================
    {
        let seedhole_json = fs::read_to_string(format!(
            "{REPORT_DIR}/review-cg2/results-bad73086-seedhole.solid.unchecked"
        ))
        .unwrap();
        // Items: 1 Sketch1, 2 Extrude1 (plate), 3 Hole1 (repeated_feature), 4 LinearPattern1 (repeat), 5 Hole2 (later_row)
        let doc_rows = [
            ("repeated_feature", 3u64),
            ("under_in_chain", 2u64),
            ("repeat", 4u64),
            ("later_row", 5u64),
        ];
        let main_seedhole = Some((true, 100_000.0 - 209.0 * PI));
        for &(rkind, rid) in &doc_rows {
            for off_mode in [OffMode::Suppressed, OffMode::RolledBack] {
                for change in [
                    Change::WholeOnToOff,
                    Change::WholeOnOffOn,
                    Change::RemoveAlone,
                ] {
                    let me = if matches!(change, Change::WholeOnToOff) {
                        main_seedhole
                    } else {
                        None
                    };
                    if let Some(r) = measure_cell(
                        &mut engine,
                        "named_seedhole",
                        "seedhole",
                        &seedhole_json,
                        4,
                        5,
                        None,
                        rkind,
                        rid,
                        off_mode,
                        change,
                        true,
                        me,
                    ) {
                        rows.push(r);
                    }
                }
            }
        }
        // Check exact floor section heights (6, 2, 6) on the named seedhole replay!
        let mut d = Document::from_json(&seedhole_json).unwrap();
        assert!(d.set_suppressed(3, true));
        assert!(d.set_whole_body(4, false));
        assert!(d.set_suppressed(3, false));
        let (ok, mesh_opt, _) = eval_doc(&mut engine, &d, 5, None);
        if let Some(m) = mesh_opt {
            let z_left = top_z_at(&m, -47.0, -14.0);
            let z_mid = top_z_at(&m, -44.0, -14.0);
            let z_right = top_z_at(&m, -41.0, -14.0);
            eprintln!(
                "ROUND3[{mode}] seedhole replay ok={ok} vol={:.6} sections=({z_left:.3}, {z_mid:.3}, {z_right:.3})",
                m.volume
            );
        }

        // pause-pre-line23 loaded directly from reviewer's file!
        let line23_json = fs::read_to_string(format!(
            "{REPORT_DIR}/review-cg2/results-bad73086-pause-pre-line23.solid.unchecked"
        ))
        .unwrap();
        // Items: 2 Extrude1, 4 Extrude2 (under_in_chain), 5 Union1 (repeated_feature), 6 LinearPattern1 (repeat), 7 Chamfer1 (later_row)
        let line23_rows = [
            ("repeated_feature", 5u64),
            ("under_in_chain", 4u64),
            ("repeat", 6u64),
            ("later_row", 7u64),
        ];
        for &(rkind, rid) in &line23_rows {
            for off_mode in [OffMode::Suppressed, OffMode::RolledBack] {
                for change in [
                    Change::WholeOffToOn,
                    Change::WholeOffOnOff,
                    Change::RemoveAlone,
                ] {
                    let me = if matches!(change, Change::WholeOffOnOff) {
                        Some((true, 102_303.0))
                    } else {
                        None
                    };
                    if let Some(r) = measure_cell(
                        &mut engine,
                        "named_pause_line23",
                        "pause-pre-line23",
                        &line23_json,
                        6,
                        7,
                        None,
                        rkind,
                        rid,
                        off_mode,
                        change,
                        true,
                        me,
                    ) {
                        rows.push(r);
                    }
                }
            }
        }
    }

    // =========================================================================
    // GROUP 2: All 96 reviewer `pause` documents (review-cg2/reread.rs:1425-1455)
    // =========================================================================
    {
        let (orig, _plate, boss_ext, u) = boss_stock(&mut engine);
        for which in ["line23", "mirror0", "circle", "grid", "mirror", "linear"] {
            let is_mirror = matches!(which, "mirror0" | "mirror");
            let mut base_feat = Document::from_json(&orig.to_json()).unwrap();
            let w_feat = create_cg_repeat(&mut base_feat, u, which, false);
            let m_feat = build_exact(&mut engine, &base_feat, w_feat);

            let (cx, cy) = match which {
                "line23" => (0., -14.),
                "mirror0" => (23., -14.),
                "mirror" => (153., -14.),
                "circle" => (139., 14.),
                _ => (93., -14.),
            };

            for site in ["left", "plate", "junction", "copy"] {
                let (p, q) = match site {
                    "left" => ([-23., -14., 18.], [-29., -14., 18.]),
                    "plate" => ([36., 32., 10.], [-50., 0., 10.]),
                    "copy" => ([cx, cy, 18.], [cx + 6., cy, 18.]),
                    _ => ([36., 32., 10.], [-29., -14., 10.]),
                };
                for k in [
                    "Chamfer",
                    "Fillet",
                    "HoleFace",
                    "SketchFaceExtrude",
                    "UpToFace",
                    "Project",
                ] {
                    if matches!(site, "junction" | "copy") && !matches!(k, "Chamfer" | "Fillet") {
                        continue;
                    }
                    let mut d_feat = Document::from_json(&base_feat.to_json()).unwrap();
                    let (root, pid) = add_later(&mut d_feat, w_feat, &m_feat, k, p, q);
                    let feat_json = d_feat.to_json();

                    // Also make a whole-body starting state for WholeOnToOff / WholeOnOffOn
                    let mut d_whole = Document::from_json(&feat_json).unwrap();
                    let whole_ready = d_whole.set_whole_body(w_feat, true);
                    let whole_json = d_whole.to_json();

                    let dname = format!("{which}/{site}/{k}");
                    let pause_key = format!("pause/{which}/{site}/{k}/after");
                    let main_exp = main_pause.get(&pause_key).copied();

                    let off_targets = [
                        ("repeated_feature", u),
                        ("under_in_chain", boss_ext),
                        ("repeat", w_feat),
                        ("later_row", root),
                    ];

                    for &(rkind, rid) in &off_targets {
                        for off_mode in [OffMode::Suppressed, OffMode::RolledBack] {
                            // Reviewer's exact pause round-trip: always full-build when repeated_feature + suppressed!
                            let is_exact_cg_pause =
                                rkind == "repeated_feature" && matches!(off_mode, OffMode::Suppressed);
                            if let Some(r) = measure_cell(
                                &mut engine,
                                "cg96_pause",
                                &dname,
                                &feat_json,
                                w_feat,
                                root,
                                pid,
                                rkind,
                                rid,
                                off_mode,
                                Change::WholeOffOnOff,
                                is_exact_cg_pause,
                                if is_exact_cg_pause { main_exp } else { None },
                            ) {
                                rows.push(r);
                            }
                            if let Some(r) = measure_cell(
                                &mut engine,
                                "cg96_pause",
                                &dname,
                                &feat_json,
                                w_feat,
                                root,
                                pid,
                                rkind,
                                rid,
                                off_mode,
                                Change::WholeOffToOn,
                                false,
                                None,
                            ) {
                                rows.push(r);
                            }
                            if whole_ready {
                                for ch in [Change::WholeOnToOff, Change::WholeOnOffOn] {
                                    if let Some(r) = measure_cell(
                                        &mut engine,
                                        "cg96_pause",
                                        &dname,
                                        &whole_json,
                                        w_feat,
                                        root,
                                        pid,
                                        rkind,
                                        rid,
                                        off_mode,
                                        ch,
                                        false,
                                        None,
                                    ) {
                                        rows.push(r);
                                    }
                                }
                            }
                            if is_mirror {
                                if let Some(r) = measure_cell(
                                    &mut engine,
                                    "cg96_pause",
                                    &dname,
                                    &feat_json,
                                    w_feat,
                                    root,
                                    pid,
                                    rkind,
                                    rid,
                                    off_mode,
                                    Change::KeepOnToOff,
                                    false,
                                    None,
                                ) {
                                    rows.push(r);
                                }
                                let mut d_koff = Document::from_json(&feat_json).unwrap();
                                if set_mirror_keep(&mut d_koff, w_feat, false) {
                                    let koff_json = d_koff.to_json();
                                    if let Some(r) = measure_cell(
                                        &mut engine,
                                        "cg96_pause",
                                        &dname,
                                        &koff_json,
                                        w_feat,
                                        root,
                                        pid,
                                        rkind,
                                        rid,
                                        off_mode,
                                        Change::KeepOffToOn,
                                        false,
                                        None,
                                    ) {
                                        rows.push(r);
                                    }
                                }
                            }
                            if let Some(r) = measure_cell(
                                &mut engine,
                                "cg96_pause",
                                &dname,
                                &feat_json,
                                w_feat,
                                root,
                                pid,
                                rkind,
                                rid,
                                off_mode,
                                Change::RemoveAlone,
                                false,
                                None,
                            ) {
                                rows.push(r);
                            }
                        }
                    }
                }
            }
        }
    }

    // =========================================================================
    // GROUP 3: Stage-2 documents (including chained repeats, Rib, Hole, Pocket,
    // WholeBody, PlaneAboveFinish, ShellOpen, and InsertWhileOff with repeat suppressed!)
    // =========================================================================
    {
        // Build representative documents for every stage-2 stock class, including chained repeats
        // where `under_in_chain` is the seed beneath an inner feature repeat!
        struct Stage2Doc {
            name: &'static str,
            pre_insert_json: String,
            body: ItemId,
            under_in_chain: ItemId,
            root: ItemId,
            plane_id: Option<ItemId>,
            repeatable_feat: bool,
        }

        let mut s2_docs: Vec<Stage2Doc> = Vec::new();

        // 3a. Boss (single repeat) with Chamfer, HoleFace, PlaneAboveFinish
        for later_kind in ["Chamfer", "HoleFace", "ShellOpen", "PlaneAboveFinish"] {
            let (mut d, _plate, boss_ext, u) = boss_stock(&mut engine);
            let m = build_exact(&mut engine, &d, u);
            let (root, pid) = add_later(&mut d, u, &m, later_kind, [-23., -14., 18.], [-29., -14., 18.]);
            s2_docs.push(Stage2Doc {
                name: match later_kind {
                    "Chamfer" => "s2_Boss_Chamfer",
                    "HoleFace" => "s2_Boss_HoleFace",
                    "ShellOpen" => "s2_Boss_ShellOpen",
                    _ => "s2_Boss_PlaneAboveFinish",
                },
                pre_insert_json: d.to_json(),
                body: u,
                under_in_chain: boss_ext,
                root,
                plane_id: pid,
                repeatable_feat: true,
            });
        }

        // 3b. Hole stock (single repeat) with HoleFace on floor
        {
            let mut d = Document::new();
            let s = d.add_sketch(Plane::Xy);
            d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = d.extrude(s, 10.).unwrap();
            let mp = build_exact(&mut engine, &d, plate);
            let at = FacePick { point: [-25., -14., 10.], normal: Z };
            let n = mp.face_name(mp.face_at(at.point, Z).unwrap() as usize).unwrap().clone();
            let (at, n) = mp.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let h1 = d.hole(plate, 10., Some(4.), at).unwrap();
            d.set_pick_names(h1, vec![Some(n)]);
            let mh = build_exact(&mut engine, &d, h1);
            let (h2, _) = add_later(&mut d, h1, &mh, "HoleFace", [-25., -14., 6.], [-25., -14., 6.]);
            s2_docs.push(Stage2Doc {
                name: "s2_Hole_HoleFace",
                pre_insert_json: d.to_json(),
                body: h1,
                under_in_chain: plate,
                root: h2,
                plane_id: None,
                repeatable_feat: true,
            });
        }

        // 3c. Pocket stock with Chamfer on pocket rim
        {
            let mut d = Document::new();
            let s = d.add_sketch(Plane::Xy);
            d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = d.extrude(s, 20.).unwrap();
            let mp = build_exact(&mut engine, &d, plate);
            let (s2, pt) = attach_sketch(&mut d, plate, &mp, [-20., -15., 20.], None);
            d.try_sketch_add(s2, Outline::Rect { center: pt, size: [10., 10.] }).unwrap();
            let (cut, tool) = d.extrude_on_body(CombineMode::Cut, plate, s2, -8.).unwrap();
            let mc = build_exact(&mut engine, &d, cut);
            let (ch, _) = add_later(&mut d, cut, &mc, "Chamfer", [-20., -15., 12.], [-25., -15., 20.]);
            s2_docs.push(Stage2Doc {
                name: "s2_Pocket_Chamfer",
                pre_insert_json: d.to_json(),
                body: cut,
                under_in_chain: tool,
                root: ch,
                plane_id: None,
                repeatable_feat: true,
            });
        }

        // 3d. BossInLinear (chained feature repeat! R1 = inner Linear, Union 1 = under_in_chain!)
        {
            let (mut d, _plate, _boss_ext, u) = boss_stock(&mut engine);
            let r1 = d
                .pattern(u, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 })
                .unwrap();
            d.set_whole_body(r1, false);
            let mr1 = build_exact(&mut engine, &d, r1);
            let (ch, _) = add_later(&mut d, r1, &mr1, "Chamfer", [-23., -14., 18.], [-29., -14., 18.]);
            s2_docs.push(Stage2Doc {
                name: "s2_BossInLinear_Chamfer",
                pre_insert_json: d.to_json(),
                body: r1,
                under_in_chain: u, // seed under inner repeat in the chain!
                root: ch,
                plane_id: None,
                repeatable_feat: true,
            });
        }

        // 3e. BossInMirror (chained feature repeat! R1 = inner Mirror, Union 1 = under_in_chain!)
        {
            let (mut d, _plate, _boss_ext, u) = boss_stock(&mut engine);
            let r1 = d.mirror_with_mode(u, Plane3::Xz, 0., true, false).unwrap();
            let mr1 = build_exact(&mut engine, &d, r1);
            let (ch, _) = add_later(&mut d, r1, &mr1, "Fillet", [-23., -14., 18.], [-29., -14., 18.]);
            s2_docs.push(Stage2Doc {
                name: "s2_BossInMirror_Fillet",
                pre_insert_json: d.to_json(),
                body: r1,
                under_in_chain: u,
                root: ch,
                plane_id: None,
                repeatable_feat: true,
            });
        }

        // 3f. HoleInLinear (chained feature repeat of Hole! R1 = inner Linear, Hole 1 = under_in_chain!)
        {
            let mut d = Document::new();
            let s = d.add_sketch(Plane::Xy);
            d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = d.extrude(s, 10.).unwrap();
            let mp = build_exact(&mut engine, &d, plate);
            let at = FacePick { point: [-25., -14., 10.], normal: Z };
            let n = mp.face_name(mp.face_at(at.point, Z).unwrap() as usize).unwrap().clone();
            let (at, n) = mp.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let h1 = d.hole(plate, 10., Some(4.), at).unwrap();
            d.set_pick_names(h1, vec![Some(n)]);
            let r1 = d
                .pattern(h1, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 })
                .unwrap();
            d.set_whole_body(r1, false);
            let mr1 = build_exact(&mut engine, &d, r1);
            let (h2, _) = add_later(&mut d, r1, &mr1, "HoleFace", [-25., -14., 6.], [-25., -14., 6.]);
            s2_docs.push(Stage2Doc {
                name: "s2_HoleInLinear_HoleFace",
                pre_insert_json: d.to_json(),
                body: r1,
                under_in_chain: h1,
                root: h2,
                plane_id: None,
                repeatable_feat: true,
            });
        }

        // 3g. WholeBody (single prism) with Chamfer
        {
            let mut d = Document::new();
            let s = d.add_sketch(Plane::Xy);
            d.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
            let prism = d.extrude(s, 20.).unwrap();
            let mp = build_exact(&mut engine, &d, prism);
            let (ch, _) = add_later(&mut d, prism, &mp, "Chamfer", [-20., -15., 20.], [-28., -15., 20.]);
            s2_docs.push(Stage2Doc {
                name: "s2_WholeBody_Chamfer",
                pre_insert_json: d.to_json(),
                body: prism,
                under_in_chain: s,
                root: ch,
                plane_id: None,
                repeatable_feat: false,
            });
        }

        for s2 in &s2_docs {
            for (rep_label, is_mirror, whole_init) in [
                ("linear_feat", false, false),
                ("linear_whole", false, true),
                ("mirror_feat", true, false),
                ("mirror_whole", true, true),
            ] {
                if !whole_init && !s2.repeatable_feat {
                    continue;
                }
                let make_rep = |d: &mut Document, body: ItemId| -> Option<ItemId> {
                    if is_mirror {
                        let (plane, off) = if whole_init {
                            (Plane3::Yz, 60.)
                        } else if s2.name == "s2_BossInMirror_Fillet" {
                            (Plane3::Yz, 0.)
                        } else {
                            (Plane3::Xz, 0.)
                        };
                        d.mirror_with_mode(body, plane, off, true, whole_init)
                    } else {
                        let (axis, sp) = if whole_init {
                            (Axis::X, 120.)
                        } else {
                            (Axis::Y, 25.)
                        };
                        let p = d.pattern(body, PatternKind::Linear { axis, spacing: sp, count: 2 })?;
                        if d.item(p)?.kind.whole_body() != Some(whole_init) {
                            d.set_whole_body(p, whole_init);
                        }
                        Some(p)
                    }
                };

                let dname = format!("{}/{rep_label}", s2.name);

                // A. InsertWhileOff across all 4 rows × 2 modes (including inserting the repeat itself suppressed!)
                let insert_targets: [(&str, Option<ItemId>); 4] = [
                    ("repeated_feature", Some(s2.body)),
                    ("under_in_chain", Some(s2.under_in_chain)),
                    ("repeat", None),
                    ("later_row", Some(s2.root)),
                ];
                for &(rkind, rid_opt) in &insert_targets {
                    for off_mode in [OffMode::Suppressed, OffMode::RolledBack] {
                        if rid_opt.is_none() && matches!(off_mode, OffMode::RolledBack) {
                            continue; // repeat doesn't exist before insert to be rolled back
                        }
                        if let Some(r) = measure_insert_while_off(
                            &mut engine,
                            "stage2_insert",
                            &dname,
                            &s2.pre_insert_json,
                            s2.body,
                            s2.root,
                            s2.plane_id,
                            rkind,
                            rid_opt,
                            off_mode,
                            make_rep,
                        ) {
                            rows.push(r);
                        }
                    }
                }

                // B. Post-insert toggles + remove_alone across all 4 rows × 2 modes!
                let mut post = Document::from_json(&s2.pre_insert_json).unwrap();
                let Some(w) = post.wrap_body(s2.body, |d| make_rep(d, s2.body)) else {
                    continue;
                };
                let post_json = post.to_json();
                let post_targets = [
                    ("repeated_feature", s2.body),
                    ("under_in_chain", s2.under_in_chain),
                    ("repeat", w),
                    ("later_row", s2.root),
                ];
                let mut changes = Vec::new();
                if s2.repeatable_feat {
                    if whole_init {
                        changes.push(Change::WholeOnToOff);
                        changes.push(Change::WholeOnOffOn);
                    } else {
                        changes.push(Change::WholeOffToOn);
                        changes.push(Change::WholeOffOnOff);
                    }
                }
                if is_mirror {
                    changes.push(Change::KeepOnToOff);
                }
                changes.push(Change::RemoveAlone);

                for &(rkind, rid) in &post_targets {
                    for off_mode in [OffMode::Suppressed, OffMode::RolledBack] {
                        for &ch in &changes {
                            if let Some(r) = measure_cell(
                                &mut engine,
                                "stage2_toggle",
                                &dname,
                                &post_json,
                                w,
                                s2.root,
                                s2.plane_id,
                                rkind,
                                rid,
                                off_mode,
                                ch,
                                matches!(off_mode, OffMode::Suppressed),
                                None,
                            ) {
                                rows.push(r);
                            }
                        }
                        if is_mirror {
                            let mut koff = Document::from_json(&post_json).unwrap();
                            if set_mirror_keep(&mut koff, w, false) {
                                if let Some(r) = measure_cell(
                                    &mut engine,
                                    "stage2_toggle",
                                    &dname,
                                    &koff.to_json(),
                                    w,
                                    s2.root,
                                    s2.plane_id,
                                    rkind,
                                    rid,
                                    off_mode,
                                    Change::KeepOffToOn,
                                    matches!(off_mode, OffMode::Suppressed),
                                    None,
                                ) {
                                    rows.push(r);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Write TSV
    let out_path = format!("{REPORT_DIR}/round3_off_{mode}.tsv");
    let mut f = fs::File::create(&out_path).unwrap();
    writeln!(
        f,
        "group\tdoc\trow_off\toff_mode\tchange\tbytes_eq_ctrl\tundo_1step_ok\tctrl_built\tactual_built\tctrl_vol\tactual_vol\tvol_eq_ctrl\tplace_eq_ctrl\tmain_vol\tmain_match\treason"
    )
    .unwrap();
    let total = rows.len();
    let bytes_eq = rows.iter().filter(|r| r.bytes_eq_ctrl).count();
    let bytes_diff = total - bytes_eq;
    let undo_ok = rows.iter().filter(|r| r.undo_1step_ok).count();
    let vol_eq = rows.iter().filter(|r| r.vol_eq_ctrl).count();
    let place_eq = rows.iter().filter(|r| r.place_eq_ctrl).count();
    let main_checked = rows.iter().filter(|r| !r.main_match.is_empty()).count();
    let main_ok = rows.iter().filter(|r| r.main_match == "true").count();
    for r in &rows {
        writeln!(
            f,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.group,
            r.doc_name,
            r.row_off_kind,
            r.off_mode,
            r.change,
            r.bytes_eq_ctrl,
            r.undo_1step_ok,
            r.ctrl_built,
            r.actual_built,
            r.ctrl_vol,
            r.actual_vol,
            r.vol_eq_ctrl,
            r.place_eq_ctrl,
            r.main_vol,
            r.main_match,
            r.reason.replace('\t', " ")
        )
        .unwrap();
    }
    eprintln!(
        "ROUND3[{mode}] total={total} bytes_eq={bytes_eq} bytes_diff={bytes_diff} undo_ok={undo_ok}/{total} vol_eq={vol_eq}/{total} place_eq={place_eq}/{total} main_match={main_ok}/{main_checked} wrote={out_path}"
    );
}
