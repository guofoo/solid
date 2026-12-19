//! repeattoggle1, stage 2 measurement probe against REAL Document::set_whole_body,
//! Document::set_mirror, and Document::wrap_body (decision N-502).
//! Writes:
//!   - insert_keep_off.tsv (N-502 (e3) measurement)
//!   - stage2_toggle_rule.tsv
//!   - stage2_toggle_roundtrip.tsv
//!   - stage2_toggle_made_after.tsv
//!   - stage2_toggle_nested_merged.tsv
use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, Outline, PickName, Plane, Plane3,
    Segment, SurfaceName, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind,
    PlaneFace, PlaneSupport, ReferencePlane,
};
use std::collections::HashSet;
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn out_dir() -> PathBuf {
    PathBuf::from(std::env::var("OUT").unwrap())
}

fn build_exact(engine: &mut MeshEngine, doc: &Document, root: ItemId) -> Arc<Mesh> {
    let hb = doc.build_history(root, engine, &|| false).expect("history");
    for (id, row) in &hb.rows {
        assert!(row.failure.is_none(), "row {id} failed: {:?}", row.reason());
    }
    hb.rows[&root].mesh.clone().expect("mesh")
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
        .filter_map(|(&id, r)| r.reason().map(|s| (id, s.replace(['\t', '\n'], " "))))
        .collect();
    if let Some(pid) = plane_id {
        if let Some(q) = doc.reference_plane_query(pid) {
            match engine.build_within(&q, CPU) {
                Ok(pm) => {
                    if let Some(se) = pm.sketch_error.as_ref() {
                        errs.push((pid, se.message.replace(['\t', '\n'], " ")));
                    }
                }
                Err(e) => errs.push((pid, e.message.replace(['\t', '\n'], " "))),
            }
        }
    }
    errs.sort_by_key(|(id, _)| *id);
    let ok = errs.is_empty();
    let mesh = hb.rows.get(&root).and_then(|r| r.mesh.clone());
    let msg = errs.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join(" || ");
    (ok, mesh, msg)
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

fn strip_next_id(s: &str) -> String {
    s.lines()
        .filter(|l| !l.trim_start().starts_with("\"next_id\":"))
        .collect::<Vec<_>>()
        .join("\n")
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

fn doc_picks_equal(a: &Document, b: &Document) -> bool {
    let mut sa: Vec<_> = a.items().iter().map(|i| (i.id, &i.pick_names)).collect();
    let mut sb: Vec<_> = b.items().iter().map(|i| (i.id, &i.pick_names)).collect();
    sa.sort_by_key(|(id, _)| *id);
    sb.sort_by_key(|(id, _)| *id);
    sa.len() == sb.len()
        && sa.iter().zip(&sb).all(|((ia, pa), (ib, pb))| {
            ia == ib
                && pa.len() == pb.len()
                && pa.iter().zip(pb.iter()).all(|(x, y)| match (x, y) {
                    (None, None) => true,
                    (Some(x), Some(y)) => picks_equal(x, y),
                    _ => false,
                })
        })
}

fn surf_has_copy_of(s: &SurfaceName, repeat_id: u64) -> bool {
    if s.item == repeat_id
        && s.role
            .strip_prefix("instance ")
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|slot| slot >= 1)
    {
        return true;
    }
    s.parents.iter().any(|p| surf_has_copy_of(p, repeat_id))
}

fn pick_has_copy_of(p: &PickName, repeat_id: u64) -> bool {
    p.faces.iter().any(|f| surf_has_copy_of(f, repeat_id))
        || p.ends.iter().flatten().any(|f| surf_has_copy_of(f, repeat_id))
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
    Boss, Pocket, Hole, Rib, WholeBody, BossInLinear, BossInMirror, HoleInLinear, WholeInLinear,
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
enum Rep { Linear1D, Linear2D, Circular, Mirror }

impl Rep {
    fn extra_copies(self) -> f64 {
        match self { Self::Linear2D => 3., _ => 1. }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TargetKind { RepeatedOnly, RestOfBody, BetweenTwo }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LaterRow {
    Fillet, Chamfer, HoleFace, HoleTwoEdges, SketchFaceExtrude,
    SketchFollowsEdge, ShellOpen, UpToFace, PlaneDirect, PlaneAboveFinish,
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
                body, rep_face: ([-20., -15., 20.], [0., 0., 1.]), rep_edge: [-15., -15., 20.],
                rep_edge2: Some(([-15., -15., 20.], [-20., -10., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])), rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]), between_edge: Some([-15., -15., 10.]),
                between_edge2: Some([-20., -10., 10.]), between_hole_pt: Some([-5., -5., 10.]),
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
                body, rep_face: ([-20., -15., 12.], [0., 0., 1.]), rep_edge: [-15., -15., 12.],
                rep_edge2: Some(([-15., -15., 12.], [-20., -10., 12.])),
                rest_face: Some(([35., 35., 20.], [0., 0., 1.])), rest_edge: Some([50., 0., 20.]),
                rest_edge2: Some([0., 50., 20.]), between_edge: Some([-15., -15., 20.]),
                between_edge2: Some([-20., -10., 20.]), between_hole_pt: Some([-5., -5., 20.]),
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
                body, rep_face: ([-20., -15., 12.], [0., 0., 1.]), rep_edge: [-15., -15., 12.],
                rep_edge2: None, rest_face: Some(([35., 35., 20.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 20.]), rest_edge2: Some([0., 50., 20.]),
                between_edge: Some([-15., -15., 20.]), between_edge2: None, between_hole_pt: None,
            }
        }
        Stock::Rib => {
            let plate = make_plate(doc, 10.);
            let sk = doc.add_sketch_placed(Plane::Xz, [0., -15., 0.], [0.; 3]).unwrap();
            doc.sketch_add_path(sk, [-24., -10.], &[
                Segment::Line { to: [-24., -14.5] },
                Segment::Line { to: [-16., -14.5] },
                Segment::Line { to: [-16., -10.] },
            ], &[]).unwrap();
            let kind = Kind::Rib { source: plate, sketch: sk, thickness: 2., flipped: false };
            let body = doc.commit_built_section(doc.revision(), &kind).unwrap();
            StockGeom {
                body, rep_face: ([-20., -15., 14.5], [0., 0., 1.]), rep_edge: [-20., -14., 14.5],
                rep_edge2: None, rest_face: Some(([35., 35., 10.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 10.]), rest_edge2: Some([0., 50., 10.]),
                between_edge: Some([-20., -14., 10.]), between_edge2: None, between_hole_pt: None,
            }
        }
        Stock::WholeBody => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
            let body = doc.extrude(s, 20.).unwrap();
            StockGeom {
                body, rep_face: ([-20., -15., 20.], [0., 0., 1.]), rep_edge: [-12., -15., 20.],
                rep_edge2: Some(([-12., -15., 20.], [-20., -7., 20.])),
                rest_face: None, rest_edge: None, rest_edge2: None,
                between_edge: None, between_edge2: None, between_hole_pt: None,
            }
        }
        Stock::BossInLinear => {
            let (_, body) = boss_at(doc, engine, -30., -30.);
            let p = linear_x(doc, body, 20., 2, false);
            StockGeom {
                body: p, rep_face: ([-30., -30., 20.], [0., 0., 1.]), rep_edge: [-25., -30., 20.],
                rep_edge2: Some(([-25., -30., 20.], [-30., -25., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])), rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]), between_edge: Some([-25., -30., 10.]),
                between_edge2: Some([-30., -25., 10.]), between_hole_pt: Some([-20., -20., 10.]),
            }
        }
        Stock::BossInMirror => {
            let (_, body) = boss_at(doc, engine, -30., -30.);
            let m = doc.mirror_with_mode(body, Plane3::Xz, -20., true, false).unwrap();
            StockGeom {
                body: m, rep_face: ([-30., -30., 20.], [0., 0., 1.]), rep_edge: [-25., -30., 20.],
                rep_edge2: Some(([-25., -30., 20.], [-30., -25., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])), rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]), between_edge: Some([-25., -30., 10.]),
                between_edge2: Some([-30., -25., 10.]), between_hole_pt: Some([-20., -20., 10.]),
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
                body: p, rep_face: ([-30., -30., 12.], [0., 0., 1.]), rep_edge: [-25., -30., 12.],
                rep_edge2: None, rest_face: Some(([35., 35., 20.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 20.]), rest_edge2: Some([0., 50., 20.]),
                between_edge: Some([-25., -30., 20.]), between_edge2: None, between_hole_pt: None,
            }
        }
        Stock::WholeInLinear => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [-30., -30.], size: [16., 16.] }).unwrap();
            let b = doc.extrude(s, 20.).unwrap();
            let p = linear_x(doc, b, 20., 2, true);
            StockGeom {
                body: p, rep_face: ([-30., -30., 20.], [0., 0., 1.]), rep_edge: [-22., -30., 20.],
                rep_edge2: Some(([-22., -30., 20.], [-30., -22., 20.])),
                rest_face: None, rest_edge: None, rest_edge2: None,
                between_edge: None, between_edge2: None, between_hole_pt: None,
            }
        }
    }
}

fn mirror_plane_off(wide: bool, stock: Stock) -> (Plane3, f64) {
    if wide { (Plane3::Yz, 60.) } else if matches!(stock, Stock::BossInMirror) { (Plane3::Yz, 0.) } else { (Plane3::Xz, 0.) }
}

fn create_repeat_for_toggle(doc: &mut Document, body: ItemId, rep: Rep, whole_body: bool, keep: bool, wide: bool, stock: Stock) -> Option<ItemId> {
    let nested = matches!(stock, Stock::BossInLinear | Stock::BossInMirror | Stock::HoleInLinear | Stock::WholeInLinear);
    let step = if wide { 120. } else if nested { 45. } else { 30. };
    match rep {
        Rep::Linear1D => Some(linear_x(doc, body, step, 2, whole_body)),
        Rep::Linear2D => {
            let p = doc.pattern(body, PatternKind::LinearGrid {
                axis: Some(Axis::X), spacing: step, count: 2,
                second: PatternDirection { axis: Axis::Y, spacing: step, count: 2 },
            })?;
            if doc.item(p)?.kind.whole_body() != Some(whole_body) { doc.set_whole_body(p, whole_body); }
            Some(p)
        }
        Rep::Circular => {
            let center = if wide { [0., -200., 0.] } else { [0., 0., 0.] };
            let p = doc.pattern(body, PatternKind::Circular { axis: Axis::Z, center, angle: 90., count: 2 })?;
            if doc.item(p)?.kind.whole_body() != Some(whole_body) { doc.set_whole_body(p, whole_body); }
            Some(p)
        }
        Rep::Mirror => {
            let (plane, off) = mirror_plane_off(wide, stock);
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
        if whole_body {
            return stock.base_volume();
        } else {
            let base = if wide && matches!(stock, Stock::Pocket | Stock::Hole | Stock::HoleInLinear) { 200_000. } else { stock.base_volume() };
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
    let copy_d = if !whole_body && wide && matches!(stock, Stock::Pocket | Stock::Hole | Stock::HoleInLinear) { 0. } else { stock.copy_delta(whole_body) };
    vol_before + extra * copy_d
}

struct BuiltLater {
    root: ItemId,
    plane_id: Option<ItemId>,
    face_loc: Option<(P3, P3)>,
    edge_loc: Option<P3>,
    hole2_pt: Option<P3>,
}

fn build_later_on(engine: &mut MeshEngine, doc: &mut Document, g: &StockGeom, stock: Stock, tk: TargetKind, later: LaterRow) -> Option<BuiltLater> {
    let m0 = build_exact(engine, doc, g.body);
    let (face_loc, edge_loc, edge2_loc, hole2_pt) = match tk {
        TargetKind::RepeatedOnly => (Some(g.rep_face), Some(g.rep_edge), g.rep_edge2, Some(g.rep_face.0)),
        TargetKind::RestOfBody => (g.rest_face, g.rest_edge, g.rest_edge.zip(g.rest_edge2), g.rest_face.map(|x| x.0)),
        TargetKind::BetweenTwo => (g.rest_face, g.between_edge, g.between_edge.zip(g.between_edge2), g.between_hole_pt),
    };
    let size = if matches!(stock, Stock::Rib) || tk == TargetKind::BetweenTwo { 0.5 } else { 1.0 };
    let (root, plane_id) = match later {
        LaterRow::Fillet | LaterRow::Chamfer => {
            let ep = edge_loc?;
            let id = if later == LaterRow::Fillet { fillet_at(engine, doc, g.body, size, ep) } else { chamfer_at(engine, doc, g.body, size, ep) };
            (id, None)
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
            (id, None)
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
            (id, None)
        }
        LaterRow::SketchFaceExtrude => {
            let (fp, fn_) = face_loc?;
            let f = m0.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m0.sketch_support(f)?;
            let fr = m0.resolve_sketch_plane(&n, &grid, plane).ok()?;
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, g.body, n, grid, plane, (fr.position, fr.rotation)).ok()?;
            doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).ok()?;
            (doc.extrude_on_body(CombineMode::Union, g.body, sk, 3.).ok()?.0, None)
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
            (doc.extrude_on_body(CombineMode::Union, g.body, sk, 3.).ok()?.0, None)
        }
        LaterRow::ShellOpen => {
            let (fp, fn_) = face_loc?;
            let at = FacePick { point: fp, normal: fn_ };
            let f = m0.face_at(fp, fn_)? as usize;
            let n = m0.face_name(f)?.clone();
            let id = doc.shell(g.body, 1.0, Some(at))?;
            doc.set_pick_names(id, vec![Some(n)]);
            (id, None)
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
            (cut, None)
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
            (doc.extrude(sk, 3.)?, Some(pid))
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
            (doc.extrude(sk, 3.)?, Some(pid))
        }
    };
    Some(BuiltLater { root, plane_id, face_loc, edge_loc, hole2_pt })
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

/// N-502 (e3): `insert_keep_off.tsv` — stage 1 matrix with Mirror put in with Keep original OFF.
fn main() {
    let mut engine = MeshEngine::new();
    let mut ma_rows = vec![
        "scenario\trepeat\tinit_whole\tinit_keep\ttoggle\tlater_row\tbuilt_before\tbuilt_after\tlanded_where\tcopy_moved_to_orig\tpick_before\tpick_after\tvol_before\tvol_after\terror".to_string(),
    ];
    let laters = ["Chamfer", "Fillet", "HoleFace", "SketchFaceExtrude", "UpToFace", "PlaneDirect"];
    for rep in [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror] {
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
                (Rep::Circular, true) => [-185., -220., 20.],
                (Rep::Mirror, true) => [140., -15., 20.],
                (Rep::Mirror, false) => [-20., 15., 20.],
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
                if init_whole { &[("Copy", copy_center, copy_edge_top, true)] }
                else { &[("RestOfBody", [35., 35., 10.], [50., 0., 10.], false), ("Copy", copy_center, copy_edge_top, true), ("BetweenCopyPlate", [35., 35., 10.], copy_edge_base, true)] }
            } else if init_whole {
                &[("RestOfBody", [35., 35., 10.], [50., 0., 10.], false), ("Original", [-20., -15., 20.], [-15., -15., 20.], false), ("Copy", copy_center, copy_edge_top, true), ("BetweenOrigPlate", [35., 35., 10.], [-15., -15., 10.], false), ("BetweenCopyPlate", [35., 35., 10.], copy_edge_base, true)]
            } else {
                &[("RestOfBody", [35., 35., 10.], [50., 0., 10.], false), ("Original", [-20., -15., 20.], [-15., -15., 20.], false), ("Copy", copy_center, copy_edge_top, true), ("BetweenOrigPlate", [35., 35., 10.], [-15., -15., 10.], false)]
            };
            let (mplane, moff) = mirror_plane_off(wide, Stock::Boss);
            for &(scen, fp, ep, is_copy) in scenarios {
                for &later in &laters {
                    if scen.starts_with("Between") && !matches!(later, "Chamfer" | "Fillet") { continue; }
                    let mut doc = Document::new();
                    let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
                    let wrapper = create_repeat_for_toggle(&mut doc, boss, rep, init_whole, init_keep, wide, Stock::Boss).unwrap();
                    let mw = build_exact(&mut engine, &doc, wrapper);
                    let (pick_item, root, plane_id): (ItemId, ItemId, Option<ItemId>) = match later {
                        "Chamfer" | "Fillet" => {
                            let Some(e) = mw.edge_at(ep) else { continue };
                            let Some(n) = mw.edge_name_at(e as usize, ep) else { continue };
                            let id = if later == "Chamfer" { doc.chamfer(wrapper, 0.5, vec![ep]).unwrap() } else { doc.fillet(wrapper, 0.5, vec![ep]).unwrap() };
                            doc.set_pick_names(id, vec![Some(n)]);
                            (id, id, None)
                        }
                        "HoleFace" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some(n) = mw.face_name(f as usize).cloned() else { continue };
                            let at = FacePick { point: fp, normal: [0., 0., 1.] };
                            let (at, n) = mw.anchored_hole_entry(&n, at).unwrap_or((at, n));
                            let id = doc.hole(wrapper, 3., Some(4.), at).unwrap();
                            doc.set_pick_names(id, vec![Some(n)]);
                            (id, id, None)
                        }
                        "SketchFaceExtrude" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some((n, grid, plane)) = mw.sketch_support(f as usize) else { continue };
                            let Ok(fr) = mw.resolve_sketch_plane(&n, &grid, plane) else { continue };
                            let sk = doc.add_sketch(plane);
                            doc.attach_sketch(sk, wrapper, n, grid, plane, (fr.position, fr.rotation)).unwrap();
                            doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).unwrap();
                            (sk, doc.extrude_on_body(CombineMode::Union, wrapper, sk, 3.).unwrap().0, None)
                        }
                        "UpToFace" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some(n) = mw.face_name(f as usize).cloned() else { continue };
                            let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
                            doc.try_sketch_add(sk, Outline::Circle { center: [fp[0], fp[1]], radius: 1.5 }).unwrap();
                            let (cut, _) = doc.extrude_on_body(CombineMode::Cut, wrapper, sk, 5.).unwrap();
                            doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).unwrap();
                            (cut, cut, None)
                        }
                        "PlaneDirect" => {
                            let Some(f) = mw.face_at(fp, [0., 0., 1.]) else { continue };
                            let Some((n, grid, plane)) = mw.sketch_support(f as usize) else { continue };
                            let pid = doc.add_reference_plane(
                                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: wrapper, grid, plane }), offset: 5. },
                                vec![n],
                            ).unwrap();
                            let sk = doc.add_sketch_on_plane(pid).unwrap();
                            doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
                            (pid, doc.extrude(sk, 3.).unwrap(), Some(pid))
                        }
                        _ => unreachable!(),
                    };
                    let (b_ok, b_m, _) = eval_doc(&mut engine, &doc, root, plane_id);
                    if !b_ok { continue; }
                    let b_vol = b_m.as_ref().unwrap().volume;
                    let pick_before = doc.item(pick_item).unwrap().pick_names[0].as_ref().map(fmt_pick).unwrap_or_default();
                    if let Some(w) = nw { assert!(doc.set_whole_body(wrapper, w)); }
                    else if let Some(k) = nk { assert!(doc.set_mirror(wrapper, mplane, moff, k)); }
                    let (a_ok, a_m, a_err) = eval_doc(&mut engine, &doc, root, plane_id);
                    let a_vol = a_m.as_ref().map_or(f64::NAN, |m| m.volume);
                    let pick_after = doc.item(pick_item).unwrap().pick_names[0].as_ref().map(fmt_pick).unwrap_or_default();
                    let landed = if !a_ok { "failed" } else {
                        let m = a_m.as_ref().unwrap();
                        match later {
                            "Chamfer" | "Fillet" => {
                                let bl = blends_of(m);
                                if bl.len() != 1 { "wrong_count" }
                                else if near_pt(bl[0], ep, if scen == "RestOfBody" { 55. } else { 8. }) {
                                    if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" }
                                } else if near_pt(bl[0], [-15., -15., 20.], 8.) || near_pt(bl[0], [-15., -15., 10.], 8.) { "original" }
                                else { "other" }
                            }
                            "HoleFace" => {
                                if m.face_at([fp[0], fp[1], fp[2] - 4.], [0., 0., 1.]).is_some() { if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" } }
                                else if m.face_at([-20., -15., 16.], [0., 0., 1.]).is_some() { "original" } else { "other" }
                            }
                            "SketchFaceExtrude" => {
                                if m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some() { if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" } }
                                else if m.face_at([-20., -15., 23.], [0., 0., 1.]).is_some() { "original" } else { "other" }
                            }
                            "UpToFace" => {
                                if m.face_at([fp[0] + 1.5, fp[1], fp[2] - 2.], [-1., 0., 0.]).is_some() { if is_copy { "copy" } else if scen == "RestOfBody" { "plate" } else { "original" } }
                                else if m.face_at([-18.5, -15., 18.], [-1., 0., 0.]).is_some() { "original" } else { "other" }
                            }
                            "PlaneDirect" => {
                                if is_copy { if pick_has_copy_of(doc.item(pick_item).unwrap().pick_names[0].as_ref().unwrap(), wrapper) { "copy" } else { "original" } }
                                else if scen == "RestOfBody" { "plate" } else { "original" }
                            }
                            _ => "other",
                        }
                    };
                    let copy_moved = is_copy && landed == "original";
                    ma_rows.push(format!(
                        "{scen}\t{rep:?}\t{init_whole}\t{init_keep}\t{tname}\t{later}\t{b_ok}\t{a_ok}\t{landed}\t{copy_moved}\t{pick_before}\t{pick_after}\t{b_vol:.3}\t{a_vol:.3}\t{a_err}"
                    ));
                }
            }
        }
    }
    std::fs::write(out_dir().join("stage2_toggle_made_after.tsv"), ma_rows.join("\n") + "\n").unwrap();

    // Nested + Merged on REAL code
    let mut nm_rows = vec![
        "group\tcase\tpick_or_later\ttoggle\tbefore_ok\tafter_ok\tvol_after\tplace_ok\terr".to_string(),
    ];
    for mirror_outer in [true, false] {
        let chain_name = if mirror_outer { "mirror_of_pattern" } else { "pattern_of_mirror" };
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
            let reflect = |p: P3| match mplane { Plane3::Yz => [2. * moff - p[0], p[1], p[2]], Plane3::Xz => [p[0], 2. * moff - p[1], p[2]], Plane3::Xy => [p[0], p[1], 2. * moff - p[2]] };
            let shift = |p: P3| [p[0] + step, p[1], p[2]];
            let ep_a = [-15., -15., 20.];
            let (ep_b, ep_c, ep_d) = if mirror_outer { (shift(ep_a), reflect(ep_a), reflect(shift(ep_a))) } else { (reflect(ep_a), shift(ep_a), shift(reflect(ep_a))) };
            let ep_r = [50., 0., 10.];
            let mirror_id = if mirror_outer { outer } else { inner };
            let toggles: Vec<(&str, ItemId, Option<bool>, Option<bool>, bool)> = if wide {
                vec![
                    ("inner_whole_off_to_on", inner, Some(true), None, false),
                    ("outer_whole_off_to_on", outer, Some(true), None, false),
                    ("inner_whole_on_to_off", inner, Some(false), None, true),
                    ("outer_whole_on_to_off", outer, Some(false), None, true),
                    (if mirror_outer { "outer_keep_on_to_off" } else { "inner_keep_on_to_off" }, mirror_id, None, Some(false), false),
                    (if mirror_outer { "outer_keep_on_off_on" } else { "inner_keep_on_off_on" }, mirror_id, None, Some(true), false),
                ]
            } else {
                vec![
                    (if mirror_outer { "outer_keep_on_to_off_tableC" } else { "inner_keep_on_to_off_tableC" }, mirror_id, None, Some(false), false),
                    (if mirror_outer { "outer_keep_on_off_on_tableC" } else { "inner_keep_on_off_on_tableC" }, mirror_id, None, Some(true), false),
                ]
            };
            for (tname, target_rep, nw, nk, start_whole_true) in toggles {
                let mut doc0 = Document::from_json(&base.to_json()).unwrap();
                if start_whole_true {
                    if target_rep == inner { assert!(doc0.set_whole_body(outer, true)); }
                    assert!(doc0.set_whole_body(target_rep, true));
                }
                let (m0_ok, m0_opt, _) = eval_doc(&mut engine, &doc0, outer, None);
                if !m0_ok { continue; }
                let m0 = m0_opt.unwrap();
                for &(plabel, ep) in &[("a_orig", ep_a), ("b_inner_copy", ep_b), ("c_outer_copy", ep_c), ("d_both_copy", ep_d), ("r_plate", ep_r)] {
                    let Some(eidx) = m0.edge_at(ep) else { continue };
                    let Some(ename) = m0.edge_name_at(eidx as usize, ep) else { continue };
                    let mut doc = Document::from_json(&doc0.to_json()).unwrap();
                    let ch = doc.chamfer(outer, 0.5, vec![ep]).unwrap();
                    doc.set_pick_names(ch, vec![Some(ename)]);
                    let (b_ok, _, _) = eval_doc(&mut engine, &doc, ch, None);
                    if !b_ok { continue; }
                    if tname.contains("on_off_on") {
                        assert!(doc.set_mirror(target_rep, mplane, moff, false));
                        assert!(doc.set_mirror(target_rep, mplane, moff, true));
                    } else if let Some(w) = nw {
                        assert!(doc.set_whole_body(target_rep, w));
                    } else if let Some(k) = nk {
                        assert!(doc.set_mirror(target_rep, mplane, moff, k));
                    }
                    let (a_ok, a_m, a_err) = eval_doc(&mut engine, &doc, ch, None);
                    let a_vol = a_m.as_ref().map_or(f64::NAN, |m| m.volume);
                    let place_ok = a_ok && a_m.as_ref().is_some_and(|m| {
                        let bl = blends_of(m);
                        bl.len() == 1 && near_pt(bl[0], ep, if plabel == "r_plate" { 55. } else { 8. })
                    });
                    nm_rows.push(format!("nested\t{chain_name}/wide={wide}\t{plabel}\t{tname}\t{b_ok}\t{a_ok}\t{a_vol:.3}\t{place_ok}\t{a_err}"));
                }
            }
        }
    }
    // Merged 42 + half-merged 2 + overlapping hole 1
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
            if !whole_stock { toggles.push((if init_whole { "whole_on_to_off" } else { "whole_off_to_on" }, Some(!init_whole), None, false)); }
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
                    if mirror_cut { d.mirror_with_mode(body, Plane3::Yz, -17., true, init_whole) }
                    else { Some(linear_x(d, body, if whole_stock { 16. } else { 10. }, 2, init_whole)) }
                }).unwrap();
                let (b_ok, _, _) = eval_doc(&mut engine, &doc, root, plane_id);
                if rt_keep {
                    assert!(doc.set_mirror(wrapper, Plane3::Yz, -17., false));
                    assert!(doc.set_mirror(wrapper, Plane3::Yz, -17., true));
                } else if let Some(w) = nw { assert!(doc.set_whole_body(wrapper, w)); }
                else if let Some(k) = nk { assert!(doc.set_mirror(wrapper, Plane3::Yz, -17., k)); }
                let (a_ok, a_m, a_err) = eval_doc(&mut engine, &doc, root, plane_id);
                let a_vol = a_m.as_ref().map_or(f64::NAN, |m| m.volume);
                let place_ok = a_ok && a_m.as_ref().is_some_and(|m| match later {
                    "Chamfer" => m.face_at([ep[0], front_y + 0.5, 19.5], [0., -FRAC_1_SQRT_2, FRAC_1_SQRT_2]).is_some(),
                    "Fillet" => m.face_at([ep[0], front_y + 0.3, 19.7], [0., -FRAC_1_SQRT_2, FRAC_1_SQRT_2]).is_some(),
                    "HoleFace" => m.face_at([fp[0], fp[1], 16.], [0., 0., 1.]).is_some(),
                    "SketchFaceExtrude" => m.face_at([fp[0], fp[1], 23.], [0., 0., 1.]).is_some(),
                    "ShellOpen" => m.face_at([fp[0], fp[1], 1.], [0., 0., 1.]).is_some(),
                    "UpToFace" => m.face_at([fp[0] + 1.5, fp[1], 18.], [-1., 0., 0.]).is_some(),
                    "PlaneAboveFinish" => m.exact_bounds.is_some_and(|[lo, hi]| near(lo[2], 25., 1e-4) && near(hi[2], 28., 1e-4)),
                    _ => false,
                });
                nm_rows.push(format!("merged42\t{label}\t{later}\t{tname}\t{b_ok}\t{a_ok}\t{a_vol:.3}\t{place_ok}\t{a_err}"));
            }
        }
    }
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
            let (b_ok, _, _) = eval_doc(&mut engine, &doc, ch, None);
            if rt_keep { assert!(doc.set_mirror(wrapper, Plane3::Yz, -17., false)); assert!(doc.set_mirror(wrapper, Plane3::Yz, -17., true)); }
            else if let Some(w) = nw { assert!(doc.set_whole_body(wrapper, w)); }
            else if let Some(k) = nk { assert!(doc.set_mirror(wrapper, Plane3::Yz, -17., k)); }
            let (a_ok, a_m, a_err) = eval_doc(&mut engine, &doc, ch, None);
            let a_vol = a_m.as_ref().map_or(f64::NAN, |m| m.volume);
            let place_ok = a_ok && a_m.as_ref().is_some_and(|m| m.face_at([-24.5, -15., 19.5], [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2]).is_some());
            nm_rows.push(format!("half_merged\torig_far_w{init_whole}\tChamfer\t{tname}\t{b_ok}\t{a_ok}\t{a_vol:.3}\t{place_ok}\t{a_err}"));
        }
    }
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
        let (b_ok, _, _) = eval_doc(&mut engine, &doc, h2, None);
        let json0 = doc.to_json();
        for (tname, steps) in [("whole_off_to_on", vec![true]), ("whole_off_on_off", vec![true, false])] {
            let mut d = Document::from_json(&json0).unwrap();
            for w in steps { assert!(d.set_whole_body(wrapper, w)); }
            let (a_ok, a_m, a_err) = eval_doc(&mut engine, &d, h2, None);
            let a_vol = a_m.as_ref().map_or(f64::NAN, |m| m.volume);
            let place_ok = a_ok && a_m.as_ref().is_some_and(|m| m.face_at([-20., -15., 8.], [0., 0., 1.]).is_some());
            nm_rows.push(format!("overlapping_hole\toverlapping_hole_linear_s6\tHoleFace\t{tname}\t{b_ok}\t{a_ok}\t{a_vol:.3}\t{place_ok}\t{a_err}"));
        }
    }
    std::fs::write(out_dir().join("stage2_toggle_nested_merged.tsv"), nm_rows.join("\n") + "\n").unwrap();
    eprintln!("stage2 made_after rows={}, nested_merged rows={}", ma_rows.len() - 1, nm_rows.len() - 1);
}
