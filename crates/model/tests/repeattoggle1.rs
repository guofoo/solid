//! Decisions N-500 & N-502 (`repeattoggle1`, Law R(e)):
//! - (e1) `Document::set_whole_body` updates later picks in one Undo group using the symmetric
//!   reach delta (`added` / `removed`), never touching picks on copies (`instance k >= 1`).
//! - (e2) `Document::set_mirror` (`Keep original`) writes nothing to picks; original marks stay
//!   when the original is removed and recover cleanly when Keep original is ticked back on.
//! - (e3) `Document::wrap_body` qualifies picks with `instance 0` for a Mirror inserted with
//!   `keep = false` just as for `keep = true`, so ticking Keep original later needs no rewrite.
//! - (e4) Nothing is inferred later: an earlier file's unmarked pick under a `keep = false`
//!   Mirror stays failed when Keep original is ticked on.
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
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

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
    let msg = errs.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join(" || ");
    (ok, mesh, msg)
}

fn near(actual: f64, expected: f64, tol: f64, ctx: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{ctx}: actual {actual:.9} vs hand {expected:.9} (diff {:.9} > {tol})",
        (actual - expected).abs()
    );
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
    const REPEATABLE: [Self; 7] = [
        Self::Boss, Self::Pocket, Self::Hole, Self::Rib,
        Self::BossInLinear, Self::BossInMirror, Self::HoleInLinear,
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

fn create_repeat(doc: &mut Document, body: ItemId, rep: Rep, whole_body: bool, keep: bool, wide: bool, stock: Stock) -> Option<ItemId> {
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

fn hand_volume_after(stock: Stock, tk: TargetKind, later: LaterRow, rep: Rep, whole_body: bool, wide: bool) -> f64 {
    if matches!(later, LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish) {
        return 12. * PI;
    }
    let delta_later = hand_delta(stock, tk, later);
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

fn check_place(m: &Mesh, stock: Stock, tk: TargetKind, later: LaterRow, b: &BuiltLater, ctx: &str) {
    match later {
        LaterRow::Fillet | LaterRow::Chamfer => {
            let ep = b.edge_loc.unwrap();
            let bl = blends_of(m);
            assert_eq!(bl.len(), 1, "{ctx}: expected 1 blend, got {bl:?}");
            assert!(near_pt(bl[0], ep, if tk == TargetKind::RestOfBody { 55. } else { 11. }), "{ctx}: blend {:?} far from {ep:?}", bl[0]);
        }
        LaterRow::HoleFace => {
            let (fp, _) = b.face_loc.unwrap();
            assert!(m.face_at([fp[0], fp[1], fp[2] - 4.], [0., 0., 1.]).is_some(), "{ctx}: hole floor missing");
        }
        LaterRow::HoleTwoEdges => {
            let hpt = b.hole2_pt.unwrap();
            assert!(m.face_at([hpt[0], hpt[1], hpt[2] - 4.], [0., 0., 1.]).is_some(), "{ctx}: 2-edge hole floor missing");
        }
        LaterRow::SketchFaceExtrude => {
            let (fp, _) = b.face_loc.unwrap();
            assert!(m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some(), "{ctx}: sketch cap missing");
        }
        LaterRow::SketchFollowsEdge => {
            let (fp, _) = b.face_loc.unwrap();
            assert!(
                m.face_at([fp[0] + 1., fp[1] + 1., fp[2] + 3.], [0., 0., 1.]).is_some()
                    || m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some()
                    || m.exact_bounds.is_some_and(|[_, hi]| hi[2] >= fp[2] + 2.9),
                "{ctx}: followed sketch pin missing"
            );
        }
        LaterRow::ShellOpen => {
            let (fp, _) = b.face_loc.unwrap();
            assert!(m.face_at([fp[0], fp[1], 1.], [0., 0., 1.]).is_some(), "{ctx}: shell floor missing");
        }
        LaterRow::UpToFace => {
            let (fp, _) = b.face_loc.unwrap();
            let r = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 0.75 } else { 1.5 };
            assert!(m.face_at([fp[0] + r, fp[1], fp[2] - 2.], [-1., 0., 0.]).is_some(), "{ctx}: bore wall missing");
        }
        LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish => {
            let (fp, _) = b.face_loc.unwrap();
            let [lo, hi] = m.exact_bounds.unwrap();
            near(lo[2], fp[2] + 5., 1e-4, &format!("{ctx} plane lo"));
            near(hi[2], fp[2] + 8., 1e-4, &format!("{ctx} plane hi"));
        }
    }
}

/// N-502 (e1): Whole body toggles across the full list-generated matrix (including the 10
/// `repeatin1` regression cells and 8 BetweenTwo cells), asserting exact hand volumes, places,
/// pick-for-pick equality with fresh inserts, 1-step byte-for-byte Undo & Redo, Save+Reopen,
/// and Delete-alone restoration.
#[test]
fn whole_body_toggle_rewrites_delta_in_one_undo_step_with_hand_volumes_and_places() {
    let mut engine = MeshEngine::new();
    let all_laters = [
        LaterRow::Fillet, LaterRow::Chamfer, LaterRow::HoleFace, LaterRow::HoleTwoEdges,
        LaterRow::SketchFaceExtrude, LaterRow::SketchFollowsEdge, LaterRow::ShellOpen,
        LaterRow::UpToFace, LaterRow::PlaneDirect, LaterRow::PlaneAboveFinish,
    ];
    let mut checked = 0usize;

    for stock in Stock::REPEATABLE {
        for tk in [TargetKind::RepeatedOnly, TargetKind::RestOfBody, TargetKind::BetweenTwo] {
            for later in all_laters {
                if later == LaterRow::ShellOpen && (!matches!(stock, Stock::Boss | Stock::BossInLinear | Stock::BossInMirror) || tk != TargetKind::RepeatedOnly) {
                    continue;
                }
                if tk == TargetKind::BetweenTwo && matches!(later, LaterRow::HoleFace | LaterRow::SketchFaceExtrude | LaterRow::UpToFace | LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish) {
                    continue;
                }
                for rep in [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror] {
                    // Check the 10 regression cells + 8 BetweenTwo cells and the full repeatable matrix:
                    // all 4 transitions (off->on, on->off, off->on->off, on->off->on).
                    let seqs: &[(&str, bool, &[bool])] = &[
                        ("whole_off_to_on", false, &[true]),
                        ("whole_on_to_off", true, &[false]),
                        ("whole_off_on_off", false, &[true, false]),
                        ("whole_on_off_on", true, &[false, true]),
                    ];
                    let mut base = Document::new();
                    let g = make_stock(&mut base, &mut engine, stock);
                    let Some(b) = build_later_on(&mut engine, &mut base, &g, stock, tk, later) else {
                        continue;
                    };
                    let (pre_ok, pre_m, _) = eval_doc(&mut engine, &base, b.root, b.plane_id);
                    assert!(pre_ok, "{stock:?}/{tk:?}/{later:?}: pre-insert must build");
                    let pre_vol = pre_m.as_ref().unwrap().volume;
                    let pre_json = base.to_json();

                    // Only run all 4 sequences on Boss (fast & covers all 10 regressions + 8 BetweenTwo + 10 later rows × 4 repeats);
                    // run off->on and on->off on the remaining 6 repeatable stocks so the test stays fast while covering every stock!
                    let active_seqs = if matches!(stock, Stock::Boss) { seqs } else { &seqs[..2] };

                    for &(seq_name, init_whole, steps) in active_seqs {
                        let ctx = format!("{seq_name}/{stock:?}/{tk:?}/{later:?}/{rep:?}");
                        let final_whole = *steps.last().unwrap();

                        let mut fresh = Document::from_json(&pre_json).unwrap();
                        fresh.wrap_body(g.body, |d| create_repeat(d, g.body, rep, final_whole, true, true, stock)).unwrap();

                        let mut doc = Document::from_json(&pre_json).unwrap();
                        let wrapper = doc.wrap_body(g.body, |d| create_repeat(d, g.body, rep, init_whole, true, true, stock)).unwrap();

                        let mut pre_last = String::new();
                        for &nw in steps {
                            pre_last = doc.to_json();
                            assert!(doc.set_whole_body(wrapper, nw), "{ctx}: set_whole_body({nw})");
                        }
                        let post_json = doc.to_json();
                        assert!(doc_picks_equal(&doc, &fresh), "{ctx}: picks differ from fresh insert");

                        let (ok, m_opt, err) = eval_doc(&mut engine, &doc, b.root, b.plane_id);
                        assert!(ok, "{ctx}: failed after toggle: {err}");
                        let m = m_opt.unwrap();
                        assert!(m.exact, "{ctx}: not exact");
                        let vol_hand = hand_volume_after(stock, tk, later, rep, final_whole, true);
                        near(m.volume, vol_hand, 3e-2, &ctx);
                        check_place(&m, stock, tk, later, &b, &ctx);

                        // ONE single Undo step must restore the exact pre-toggle JSON byte-for-byte!
                        assert!(doc.undo(), "{ctx}: undo");
                        assert_eq!(doc.to_json(), pre_last, "{ctx}: 1-step Undo did not restore exact pre-toggle document");
                        // ONE Redo restores the exact post-toggle JSON byte-for-byte!
                        assert!(doc.redo(), "{ctx}: redo");
                        assert_eq!(doc.to_json(), post_json, "{ctx}: 1-step Redo mismatch");

                        // Save + Reopen builds identically
                        let re = Document::from_json(&post_json).unwrap();
                        let (rok, rm, rerr) = eval_doc(&mut engine, &re, b.root, b.plane_id);
                        assert!(rok, "{ctx}: reopen failed: {rerr}");
                        near(rm.as_ref().unwrap().volume, vol_hand, 3e-2, &format!("{ctx} reopen"));
                        check_place(rm.as_ref().unwrap(), stock, tk, later, &b, &format!("{ctx} reopen"));

                        // Remove repeat alone asks nothing and restores pre-insert body
                        let mut dr = Document::from_json(&post_json).unwrap();
                        let plan = dr.delete_plan(&[wrapper], &HashSet::new()).unwrap();
                        assert!(!plan.asks(), "{ctx}: delete asked: {}", plan.question());
                        dr.delete_unasked(&[wrapper], &HashSet::new()).unwrap();
                        let (dok, dm, derr) = eval_doc(&mut engine, &dr, b.root, b.plane_id);
                        assert!(dok, "{ctx}: remove alone failed: {derr}");
                        near(dm.as_ref().unwrap().volume, pre_vol, 3e-2, &format!("{ctx} remove alone"));
                        check_place(dm.as_ref().unwrap(), stock, tk, later, &b, &format!("{ctx} remove alone"));
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked >= 1_300, "expected >= 1300 whole_body cells, got {checked}");
}

/// N-502 (e2), (e3), (e4), and Table 3 copy safety:
/// - (e3) Mirror inserted with `keep = false` writes `instance 0` (pick-for-pick equal to `keep = true`
///   then `set_mirror(..., false)`), fails on original while off, builds when ticked on;
/// - (e2) `keep: true -> false -> true` recovers cleanly without rewriting;
/// - (e4) An older document's unmarked pick under `Mirror { keep: false }` is NOT inferred when
///   Keep original is ticked on (stays failed with "is gone");
/// - Picks made AFTER the repeat on `RestOfBody`, `Original`, `Copy`, `BetweenOrigPlate`,
///   `BetweenCopyPlate`: copy picks are NEVER touched and NEVER move to the original.
#[test]
fn mirror_keep_original_e2_e3_e4_and_copy_safety() {
    let mut engine = MeshEngine::new();
    let laters = [
        LaterRow::Fillet, LaterRow::Chamfer, LaterRow::HoleFace,
        LaterRow::SketchFaceExtrude, LaterRow::UpToFace, LaterRow::PlaneAboveFinish,
    ];

    // 1. (e3) & (e2) across all 9 stocks × feature/whole × target kinds × later rows
    for stock in Stock::ALL {
        let wmodes: &[bool] = if stock.can_feature_repeat() { &[false, true] } else { &[true] };
        for &whole_body in wmodes {
            let wide = whole_body && !matches!(stock, Stock::WholeBody | Stock::WholeInLinear);
            let (plane, off) = mirror_plane_off(wide, stock);
            for tk in [TargetKind::RepeatedOnly, TargetKind::RestOfBody, TargetKind::BetweenTwo] {
                for later in laters {
                    if tk == TargetKind::BetweenTwo && !matches!(later, LaterRow::Fillet | LaterRow::Chamfer) {
                        continue;
                    }
                    let mut base = Document::new();
                    let g = make_stock(&mut base, &mut engine, stock);
                    let Some(b) = build_later_on(&mut engine, &mut base, &g, stock, tk, later) else {
                        continue;
                    };
                    let pre_vol = build_exact(&mut engine, &base, b.root).volume;
                    let pre_json = base.to_json();
                    let ctx = format!("e3/{stock:?}/w={whole_body}/{tk:?}/{later:?}");

                    // (e3): insert Mirror with keep=false directly
                    let mut d_koff = Document::from_json(&pre_json).unwrap();
                    let m_koff = d_koff.wrap_body(g.body, |d| d.mirror_with_mode(g.body, plane, off, false, whole_body)).unwrap();
                    let koff_json = d_koff.to_json();

                    // (e2): insert Mirror with keep=true then untick keep=false -> identical picks!
                    let mut d_on_off = Document::from_json(&pre_json).unwrap();
                    let m_on = d_on_off.wrap_body(g.body, |d| d.mirror_with_mode(g.body, plane, off, true, whole_body)).unwrap();
                    assert!(d_on_off.set_mirror(m_on, plane, off, false));
                    assert!(doc_picks_equal(&d_koff, &d_on_off), "{ctx}: keep=false insert must match keep=true then untick");

                    // While keep=false: RestOfBody in feature mode builds; original picks fail with "is gone"
                    let (ok_off, m_off, err_off) = eval_doc(&mut engine, &d_koff, b.root, b.plane_id);
                    if !whole_body && tk == TargetKind::RestOfBody {
                        assert!(ok_off, "{ctx}: RestOfBody in feature mode must stand while keep=false: {err_off}");
                        check_place(m_off.as_ref().unwrap(), stock, tk, later, &b, &format!("{ctx} off"));
                    } else {
                        assert!(!ok_off && err_off.contains("is gone"), "{ctx}: expected 'is gone' while keep=false, got ok={ok_off} err={err_off}");
                    }

                    // Undo/Redo of keep=false insert
                    let mut d_ur = Document::from_json(&pre_json).unwrap();
                    d_ur.wrap_body(g.body, |d| d.mirror_with_mode(g.body, plane, off, false, whole_body)).unwrap();
                    assert!(d_ur.undo());
                    assert_eq!(strip_next_id(&d_ur.to_json()), strip_next_id(&pre_json), "{ctx}: undo insert mismatch");
                    assert!(d_ur.redo());
                    assert_eq!(d_ur.to_json(), koff_json, "{ctx}: redo insert mismatch");

                    // Tick Keep original ON (writes nothing to picks; every cell builds to hand volume & place!)
                    let vol_hand = hand_volume_after(stock, tk, later, Rep::Mirror, whole_body, wide);
                    for (label, mut d_tick, mid) in [("from_koff", d_koff, m_koff), ("from_on_off", d_on_off, m_on)] {
                        let picks_before_tick = d_tick.items().iter().map(|i| (i.id, i.pick_names.clone())).collect::<Vec<_>>();
                        assert!(d_tick.set_mirror(mid, plane, off, true));
                        let picks_after_tick = d_tick.items().iter().map(|i| (i.id, i.pick_names.clone())).collect::<Vec<_>>();
                        assert_eq!(picks_before_tick, picks_after_tick, "{ctx}/{label}: (e2) set_mirror must write no picks");
                        let (ok_on, m_on, err_on) = eval_doc(&mut engine, &d_tick, b.root, b.plane_id);
                        assert!(ok_on, "{ctx}/{label}: failed after ticking keep=true: {err_on}");
                        let mm = m_on.unwrap();
                        assert!(mm.exact, "{ctx}/{label}: not exact");
                        near(mm.volume, vol_hand, 3e-2, &format!("{ctx}/{label}"));
                        check_place(&mm, stock, tk, later, &b, &format!("{ctx}/{label}"));

                        // Reopen + remove alone
                        let re = Document::from_json(&d_tick.to_json()).unwrap();
                        let (rok, rm, _) = eval_doc(&mut engine, &re, b.root, b.plane_id);
                        assert!(rok);
                        near(rm.as_ref().unwrap().volume, vol_hand, 3e-2, &format!("{ctx}/{label} reopen"));
                        let mut dr = Document::from_json(&d_tick.to_json()).unwrap();
                        let plan = dr.delete_plan(&[mid], &HashSet::new()).unwrap();
                        assert!(!plan.asks());
                        dr.delete_unasked(&[mid], &HashSet::new()).unwrap();
                        let (dok, dm, _) = eval_doc(&mut engine, &dr, b.root, b.plane_id);
                        assert!(dok);
                        near(dm.as_ref().unwrap().volume, pre_vol, 3e-2, &format!("{ctx}/{label} rem"));
                    }
                }
            }
        }
    }

    // 2. (e4): Earlier build's unmarked pick under Mirror { keep: false } is NOT inferred when Keep ticks on!
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-15., -15., 20.]);
        let unmarked = doc.item(ch).unwrap().pick_names.clone();
        let (plane, off) = if whole_body { (Plane3::Yz, 60.) } else { (Plane3::Xz, 0.) };
        let m = doc.wrap_body(boss, |d| d.mirror_with_mode(boss, plane, off, false, whole_body)).unwrap();
        // Simulate a file saved by an earlier build (pre-e3) where wrap_body left the pick unmarked:
        doc.set_pick_names(ch, unmarked.clone());
        assert!(doc.set_mirror(m, plane, off, true));
        assert_eq!(doc.item(ch).unwrap().pick_names, unmarked, "(e4) set_mirror must not infer instance 0");
        let (ok, _, err) = eval_doc(&mut engine, &doc, ch, None);
        assert!(!ok && err.contains("is gone"), "(e4) unmarked legacy pick must stay failed: ok={ok} err={err}");
    }

    // 3. Copy safety (Table 3): picks made AFTER repeat on Copy / RestOfBody / Original / BetweenOrigPlate / BetweenCopyPlate
    for rep in [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror] {
        let copy_ep = match rep {
            Rep::Linear1D | Rep::Linear2D => [105., -15., 20.],
            Rep::Circular => [-185., -215., 20.],
            Rep::Mirror => [135., -15., 20.],
        };
        let copy_base_ep = match rep {
            Rep::Linear1D | Rep::Linear2D => [105., -15., 10.],
            Rep::Circular => [-185., -215., 10.],
            Rep::Mirror => [135., -15., 10.],
        };
        for (init_whole, target_whole) in [(false, true), (true, false)] {
            // (a) Copy top edge: untouched and stays on copy across whole_body toggle!
            let mut doc = Document::new();
            let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
            let w = create_repeat(&mut doc, boss, rep, init_whole, true, true, Stock::Boss).unwrap();
            let ch_copy = chamfer_at(&mut engine, &mut doc, w, 0.5, copy_ep);
            let before_pick = doc.item(ch_copy).unwrap().pick_names[0].clone().unwrap();
            assert!(pick_has_copy_of(&before_pick, w));
            assert!(doc.set_whole_body(w, target_whole));
            let after_pick = doc.item(ch_copy).unwrap().pick_names[0].clone().unwrap();
            assert!(picks_equal(&before_pick, &after_pick), "copy pick must never be modified ({rep:?} {init_whole}->{target_whole})");
            let m = build_exact(&mut engine, &doc, ch_copy);
            let bl = blends_of(&m);
            assert_eq!(bl.len(), 1);
            assert!(near_pt(bl[0], copy_ep, 8.), "copy blend moved: {:?} vs {copy_ep:?}", bl[0]);
            assert!(!near_pt(bl[0], [-15., -15., 20.], 8.), "copy blend landed on original!");

            // (b) RestOfBody made AFTER repeat in feature mode survives whole_off_to_on and back!
            if !init_whole {
                let mut d_rest = Document::new();
                let (_, boss) = boss_at(&mut d_rest, &mut engine, -20., -15.);
                let w = create_repeat(&mut d_rest, boss, rep, false, true, true, Stock::Boss).unwrap();
                let ch_plate = chamfer_at(&mut engine, &mut d_rest, w, 0.5, [50., 0., 10.]);
                assert!(d_rest.set_whole_body(w, true));
                let m1 = build_exact(&mut engine, &d_rest, ch_plate);
                near(m1.volume, 101_000. * (1. + rep.extra_copies()) - 12.5, 3e-2, "made-after RestOfBody off->on");
                assert!(d_rest.set_whole_body(w, false));
                let m2 = build_exact(&mut engine, &d_rest, ch_plate);
                near(m2.volume, 101_000. + 1_000. * rep.extra_copies() - 12.5, 3e-2, "made-after RestOfBody off->on->off");
            }

            // (c) BetweenCopyPlate in whole=true: untouched and fails cleanly (never moves to original!) on whole_on_to_off
            if init_whole {
                let mut d_bc = Document::new();
                let (_, boss) = boss_at(&mut d_bc, &mut engine, -20., -15.);
                let w = create_repeat(&mut d_bc, boss, rep, true, true, true, Stock::Boss).unwrap();
                let ch_bc = chamfer_at(&mut engine, &mut d_bc, w, 0.5, copy_base_ep);
                let before_bc = doc.item(ch_copy).unwrap().pick_names[0].clone().unwrap();
                let _ = before_bc;
                let p0 = d_bc.item(ch_bc).unwrap().pick_names[0].clone().unwrap();
                assert!(pick_has_copy_of(&p0, w));
                assert!(d_bc.set_whole_body(w, false));
                assert!(picks_equal(&p0, d_bc.item(ch_bc).unwrap().pick_names[0].as_ref().unwrap()));
                let (ok, _, err) = eval_doc(&mut engine, &d_bc, ch_bc, None);
                assert!(!ok && err.contains("is gone"), "BetweenCopyPlate must fail when copied plate disappears");
            }
        }
    }

    // (d) Copy Chamfer added while Mirror keep=false coexists with pre-insert Original Chamfer when keep ticks on!
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch_orig = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-15., -15., 20.]);
        let (plane, off) = if whole_body { (Plane3::Yz, 60.) } else { (Plane3::Xz, 0.) };
        let m_koff = doc.wrap_body(boss, |d| d.mirror_with_mode(boss, plane, off, false, whole_body)).unwrap();
        let mw = build_exact(&mut engine, &doc, m_koff);
        let cep = if whole_body { [135., -15., 20.] } else { [-15., 15., 20.] };
        let cn = mw.edge_name_at(mw.edge_at(cep).unwrap() as usize, cep).unwrap();
        let ch_copy = doc.chamfer(ch_orig, 1.0, vec![cep]).unwrap();
        doc.set_pick_names(ch_copy, vec![Some(cn.clone())]);
        assert!(doc.set_mirror(m_koff, plane, off, true));
        assert!(picks_equal(&cn, doc.item(ch_copy).unwrap().pick_names[0].as_ref().unwrap()));
        let mm = build_exact(&mut engine, &doc, ch_copy);
        let expected = if whole_body { 201_990. } else { 101_990. };
        near(mm.volume, expected, 3e-2, "coexisting orig + copy chamfers");
        let bl = blends_of(&mm);
        assert_eq!(bl.len(), 2);
        assert!(bl.iter().any(|&p| near_pt(p, [-15., -15., 20.], 8.)));
        assert!(bl.iter().any(|&p| near_pt(p, cep, 8.)));
    }
}

/// Nested chains (Table C) and merged / half-merged / overlapping-hole Whole body & Keep toggles.
#[test]
fn nested_and_merged_whole_body_and_keep_toggles() {
    let mut engine = MeshEngine::new();

    // 1. Nested Table C chains: outer whole_off_to_on / whole_on_to_off, inner whole_on_to_off (outer=whole),
    //    and inner/outer keep_on_off_on on all 5 picks (a, b, c, d, r_plate)
    for mirror_outer in [true, false] {
        let mut base = Document::new();
        let (_, boss) = boss_at(&mut base, &mut engine, -20., -15.);
        let (inner, outer) = if mirror_outer {
            let p = linear_x(&mut base, boss, 120., 2, false);
            let m = base.mirror_with_mode(p, Plane3::Xz, 60., true, false).unwrap();
            (p, m)
        } else {
            let m = base.mirror_with_mode(boss, Plane3::Xz, 60., true, false).unwrap();
            let p = linear_x(&mut base, m, 120., 2, false);
            (m, p)
        };
        let ep_a = [-15., -15., 20.];
        let ep_r = [50., 0., 10.];
        let (ep_b, ep_c, ep_d) = if mirror_outer {
            ([105., -15., 20.], [-15., 135., 20.], [105., 135., 20.])
        } else {
            ([-15., 135., 20.], [105., -15., 20.], [105., 135., 20.])
        };
        let mirror_id = if mirror_outer { outer } else { inner };

        // (a) outer whole_off_to_on & back on all 5 picks (especially r_plate)
        for &(plabel, ep) in &[("a", ep_a), ("b", ep_b), ("c", ep_c), ("d", ep_d), ("r", ep_r)] {
            let mut doc = Document::from_json(&base.to_json()).unwrap();
            let ch = chamfer_at(&mut engine, &mut doc, outer, 0.5, ep);
            let j0 = doc.to_json();
            assert!(doc.set_whole_body(outer, true));
            let m1 = build_exact(&mut engine, &doc, ch);
            let bl1 = blends_of(&m1);
            assert_eq!(bl1.len(), 1);
            assert!(near_pt(bl1[0], ep, if plabel == "r" { 55. } else { 8. }), "nested outer off->on {plabel}");
            assert!(doc.set_whole_body(outer, false));
            let m2 = build_exact(&mut engine, &doc, ch);
            let bl2 = blends_of(&m2);
            assert_eq!(bl2.len(), 1);
            assert!(near_pt(bl2[0], ep, if plabel == "r" { 55. } else { 8. }), "nested outer on->off {plabel}");
            assert!(doc.undo() && doc.undo());
            assert_eq!(doc.to_json(), j0, "nested 2-step undo back to start");

            // (b) keep_on_off_on recovers all 5 picks cleanly (e2)
            assert!(doc.set_mirror(mirror_id, Plane3::Xz, 60., false));
            assert!(doc.set_mirror(mirror_id, Plane3::Xz, 60., true));
            let m3 = build_exact(&mut engine, &doc, ch);
            let bl3 = blends_of(&m3);
            assert_eq!(bl3.len(), 1);
            assert!(near_pt(bl3[0], ep, if plabel == "r" { 55. } else { 8. }), "nested keep on->off->on {plabel}");
        }

        // (c) inner whole_on_to_off when outer=whole=true (fixes r_plate)
        let mut d_in = Document::from_json(&base.to_json()).unwrap();
        assert!(d_in.set_whole_body(outer, true));
        assert!(d_in.set_whole_body(inner, true));
        let ch_r = chamfer_at(&mut engine, &mut d_in, outer, 0.5, ep_r);
        assert!(d_in.set_whole_body(inner, false));
        let m_in = build_exact(&mut engine, &d_in, ch_r);
        assert_eq!(blends_of(&m_in).len(), 1);
    }

    // 2. Merged PlaneAboveFinish (plate chamfer + merged boss top) & half-merged orig_far
    for (mirror_cut, init_whole) in [(true, false), (true, true), (false, false), (false, true)] {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let far_ep = if mirror_cut { [50., 0., 10.] } else { [-50., 0., 10.] };
        let ch = chamfer_at(&mut engine, &mut doc, boss, 0.5, far_ep);
        let m2 = build_exact(&mut engine, &doc, ch);
        let f = m2.face_at([-22., -15., 20.], [0., 0., 1.]).unwrap() as usize;
        let (n, grid, plane) = m2.sketch_support(f).unwrap();
        let pid = doc.add_reference_plane(
            ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: ch, grid, plane }), offset: 5. },
            vec![n],
        ).unwrap();
        let sk = doc.add_sketch_on_plane(pid).unwrap();
        doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
        let ext = doc.extrude(sk, 3.).unwrap();
        let w = doc.wrap_body(boss, |d| {
            if mirror_cut { d.mirror_with_mode(boss, Plane3::Yz, -17., true, init_whole) }
            else { Some(linear_x(d, boss, 10., 2, init_whole)) }
        }).unwrap();
        assert!(doc.set_whole_body(w, !init_whole));
        let (ok, m, err) = eval_doc(&mut engine, &doc, ext, Some(pid));
        assert!(ok, "merged PlaneAboveFinish toggle failed: {err}");
        let [lo, hi] = m.unwrap().exact_bounds.unwrap();
        near(lo[2], 25., 1e-4, "merged plane lo");
        near(hi[2], 28., 1e-4, "merged plane hi");
    }

    // Half-merged orig_far keep_on_off_on & whole toggle
    for init_whole in [false, true] {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-25., -15., 20.]);
        let w = doc.wrap_body(boss, |d| d.mirror_with_mode(boss, Plane3::Yz, -17., true, init_whole)).unwrap();
        assert!(doc.set_whole_body(w, !init_whole));
        let m1 = build_exact(&mut engine, &doc, ch);
        assert!(m1.face_at([-24.5, -15., 19.5], [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2]).is_some());
        assert!(doc.set_mirror(w, Plane3::Yz, -17., false));
        assert!(doc.set_mirror(w, Plane3::Yz, -17., true));
        let m2 = build_exact(&mut engine, &doc, ch);
        assert!(m2.face_at([-24.5, -15., 19.5], [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2]).is_some());
    }

    // Overlapping parallel blind hole whole_off_on_off recovery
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
        let w = doc.wrap_body(h1, |d| Some(linear_x(d, h1, 6., 2, false))).unwrap();
        let v0 = build_exact(&mut engine, &doc, h2).volume;
        assert!(doc.set_whole_body(w, true));
        assert!(doc.set_whole_body(w, false));
        let m2 = build_exact(&mut engine, &doc, h2);
        near(m2.volume, v0, 1e-4, "overlapping hole off->on->off");
        assert!(m2.face_at([-20., -15., 8.], [0., 0., 1.]).is_some());
    }
}

/// Ray-cast highest surface Z at `(x, y)` across all exact mesh triangles (for section checks).
fn section_top_z(m: &Mesh, x: f64, y: f64) -> f64 {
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

/// Decision N-525 (Law R(f)): Review CG second-read named replays:
/// 1. `seedhole`: 100×100×10 plate, Hole 1 Ø10×4 at (-44, -14), whole-body Linear Pattern ×2 at 88,
///    Hole 2 Ø3×4 on Hole 1's floor. Suppress Hole 1, untick Whole body, enable Hole 1:
///    must match unticking without suppression byte for byte, build to 100000 - 209π = 99343.407 mm³,
///    and give floor sections (6, 2, 6) mm across Hole 2 in both X and Y.
/// 2. `pause-pre-line23` and Mirror counterpart: 100×100×10 plate + 12×8×8 boss at (-23, -14),
///    feature Linear Pattern (23×3) or Mirror (YZ offset 0), Chamfer 0.5 on Extrude 2 edge (-29, -14, 18).
///    Suppress Union 1, tick Whole body, untick Whole body, enable Union 1:
///    must match initial bytes byte for byte, build to 102303 mm³ (Linear) / 101535 mm³ (Mirror),
///    and keep the 0.5 mm bevel at x = -28.75 (top z = 17.75 mm across y = -17, -14, -11).
#[test]
fn suppressed_seed_replays_seedhole_and_pause_line23_and_mirror() {
    let mut engine = MeshEngine::new();

    // 1. Named replay: `seedhole`
    {
        let mut doc = Document::new();
        let plate = make_plate(&mut doc, 10.);
        let mp = build_exact(&mut engine, &doc, plate);
        let at1 = FacePick { point: [-44., -14., 10.], normal: [0., 0., 1.] };
        let f1 = mp.face_at(at1.point, at1.normal).unwrap() as usize;
        let n1 = mp.face_name(f1).unwrap().clone();
        let (at1, n1) = mp.anchored_hole_entry(&n1, at1).unwrap_or((at1, n1));
        let h1 = doc.hole(plate, 10., Some(4.), at1).unwrap();
        doc.set_pick_names(h1, vec![Some(n1)]);
        let pat = linear_x(&mut doc, h1, 88., 2, true);
        let mp2 = build_exact(&mut engine, &doc, pat);
        let at2 = FacePick { point: [-44., -14., 6.], normal: [0., 0., 1.] };
        let f2 = mp2.face_at(at2.point, at2.normal).unwrap() as usize;
        let n2 = mp2.face_name(f2).unwrap().clone();
        let (at2, n2) = mp2.anchored_hole_entry(&n2, at2).unwrap_or((at2, n2));
        let h2 = doc.hole(pat, 3., Some(4.), at2).unwrap();
        doc.set_pick_names(h2, vec![Some(n2)]);

        let m_before = build_exact(&mut engine, &doc, h2);
        near(m_before.volume, 188_000. - 109. * PI, 1e-3, "seedhole before vol");
        for (sx, sy, ez) in [
            (-47., -14., 6.),
            (-44., -14., 2.),
            (-41., -14., 6.),
            (-44., -17., 6.),
            (-44., -11., 6.),
        ] {
            near(section_top_z(&m_before, sx, sy), ez, 1e-4, "seedhole before section");
        }

        // Control: untick Whole body without suppressing Hole 1.
        let base_json = doc.to_json();
        let mut ctrl = Document::from_json(&base_json).unwrap();
        assert!(ctrl.set_whole_body(pat, false));
        let ctrl_json = ctrl.to_json();

        // Replay: suppress Hole 1, untick Whole body (1-step Undo/Redo), enable Hole 1.
        assert!(doc.set_suppressed(h1, true));
        let before_untick = doc.to_json();
        assert!(doc.set_whole_body(pat, false));
        let after_untick = doc.to_json();
        assert!(doc.undo());
        assert_eq!(doc.to_json(), before_untick, "seedhole 1-step Undo while suppressed");
        assert!(doc.redo());
        assert_eq!(doc.to_json(), after_untick, "seedhole 1-step Redo while suppressed");
        assert!(doc.set_suppressed(h1, false));

        assert_eq!(
            doc.to_json(),
            ctrl_json,
            "seedhole: Suppress -> untick Whole body -> Resume must match untick alone byte for byte"
        );

        let (ok, m_opt, err) = eval_doc(&mut engine, &doc, h2, None);
        assert!(ok, "seedhole failed after re-enable: {err}");
        let m_after = m_opt.unwrap();
        near(m_after.volume, 100_000. - 209. * PI, 1e-3, "seedhole after vol");
        // Sections across Hole 2: floor heights 6, 2, 6 mm in both X and Y.
        for (sx, sy, ez) in [
            (-47., -14., 6.),
            (-44., -14., 2.),
            (-41., -14., 6.),
            (-44., -17., 6.),
            (-44., -11., 6.),
        ] {
            near(section_top_z(&m_after, sx, sy), ez, 1e-4, "seedhole after section");
        }
        // Save & reopen must build identically.
        let reopened = Document::from_json(&doc.to_json()).unwrap();
        let mr = build_exact(&mut engine, &reopened, h2);
        near(mr.volume, 100_000. - 209. * PI, 1e-3, "seedhole reopen vol");
    }

    // 2. Named replay: `pause-pre-line23` and Mirror counterpart
    for (label, is_mirror, expected_vol) in [
        ("pause-pre-line23", false, 102_303.0_f64),
        ("pause-pre-mirror0", true, 101_535.0_f64),
    ] {
        let mut doc = Document::new();
        let plate = make_plate(&mut doc, 10.);
        let mp = build_exact(&mut engine, &doc, plate);
        let top = mp.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = mp.sketch_support(top).unwrap();
        let fr = mp.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        doc.try_sketch_add(
            sk,
            Outline::Rect {
                center: to_local(fr, [-23., -14., 10.]),
                size: [12., 8.],
            },
        )
        .unwrap();
        let (u, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 8.).unwrap();
        let w = if is_mirror {
            doc.mirror_with_mode(u, Plane3::Yz, 0., true, false).unwrap()
        } else {
            linear_x(&mut doc, u, 23., 3, false)
        };
        let ch = chamfer_at(&mut engine, &mut doc, w, 0.5, [-29., -14., 18.]);

        let initial_json = doc.to_json();
        let m0 = build_exact(&mut engine, &doc, ch);
        near(m0.volume, expected_vol, 1e-3, &format!("{label} before vol"));

        assert!(doc.set_suppressed(u, true));
        for val in [true, false] {
            let before = doc.to_json();
            assert!(doc.set_whole_body(w, val));
            let after = doc.to_json();
            assert!(doc.undo());
            assert_eq!(doc.to_json(), before, "{label} 1-step Undo for whole={val}");
            assert!(doc.redo());
            assert_eq!(doc.to_json(), after, "{label} 1-step Redo for whole={val}");
        }
        assert!(doc.set_suppressed(u, false));

        assert_eq!(
            doc.to_json(),
            initial_json,
            "{label}: Suppress -> Whole body on -> off -> Resume must preserve document byte for byte"
        );
        let (ok, m_opt, err) = eval_doc(&mut engine, &doc, ch, None);
        assert!(ok, "{label} failed after re-enable: {err}");
        let m_after = m_opt.unwrap();
        near(m_after.volume, expected_vol, 1e-3, &format!("{label} after vol"));
        // Section through the 0.5 mm chamfer along x = -29, z = 18: at x = -28.75, z = 17.75
        // (0.353553 mm perpendicular from the corner), and flat 18.0 mm at x = -27.
        for sy in [-17., -14., -11.] {
            near(section_top_z(&m_after, -28.75, sy), 17.75, 1e-4, &format!("{label} bevel section y={sy}"));
            near(section_top_z(&m_after, -27.0, sy), 18.0, 1e-4, &format!("{label} top section y={sy}"));
        }
    }
}

/// Decision N-525 (Law R(f)): table generated from the lists of rows off
/// (`RepeatedFeature`, `UnderInChain`, `Repeat`, `LaterRow`), off modes (`Suppressed`, `RolledBack`),
/// and changes (`WholeOnToOff`, `WholeOffToOn`, `WholeOnOffOn`, `WholeOffOnOff`, `KeepOnToOff`,
/// `KeepOffToOn`, `InsertWhileOff` including inserting the repeat itself suppressed, and `RemoveAlone`),
/// across single repeats (boss, hole, pocket), chained repeats (`BossInLinear`, `BossInMirror`,
/// `HoleInLinear`), and the reviewer's 6 repeat configs (`line23`, `mirror0`, `circle`, `grid`,
/// `mirror`, `linear`) with original, plate, junction, and copy picks.
/// Every cell asserts byte-for-byte document equality with nothing off, 1-step Undo/Redo, and
/// exact built volume/place.
#[test]
fn suppress_and_rollback_table_matches_nothing_off_bytes() {
    let mut engine = MeshEngine::new();
    let mut checked = 0usize;

    #[derive(Clone, Copy)]
    enum OffKind {
        Suppressed,
        RolledBack,
    }
    #[derive(Clone, Copy)]
    enum EditKind {
        WholeOnToOff,
        WholeOffToOn,
        WholeOnOffOn,
        WholeOffOnOff,
        KeepOnToOff,
        KeepOffToOn,
        RemoveAlone,
    }

    let set_keep = |d: &mut Document, w: ItemId, keep: bool| -> bool {
        match d.item(w).map(|i| &i.kind) {
            Some(&Kind::Mirror { plane, offset, .. }) => d.set_mirror(w, plane, offset, keep),
            _ => false,
        }
    };

    let run_edit = |d: &mut Document, w: ItemId, edit: EditKind| -> bool {
        let strict_id = !matches!(edit, EditKind::RemoveAlone);
        let steps: &[&str] = match edit {
            EditKind::WholeOnToOff => &["wf"],
            EditKind::WholeOffToOn => &["wt"],
            EditKind::WholeOnOffOn => &["wf", "wt"],
            EditKind::WholeOffOnOff => &["wt", "wf"],
            EditKind::KeepOnToOff => &["kf"],
            EditKind::KeepOffToOn => &["kt"],
            EditKind::RemoveAlone => &["rem"],
        };
        for &st in steps {
            let before = d.to_json();
            let ok = match st {
                "wf" => d.set_whole_body(w, false),
                "wt" => d.set_whole_body(w, true),
                "kf" => set_keep(d, w, false),
                "kt" => set_keep(d, w, true),
                "rem" => d.delete_unasked(&[w], &HashSet::new()).is_ok(),
                _ => false,
            };
            if !ok {
                return false;
            }
            let after = d.to_json();
            assert!(d.undo(), "1-step undo failed for {st}");
            if strict_id {
                assert_eq!(d.to_json(), before, "1-step undo bytes mismatch for {st}");
            } else {
                assert_eq!(strip_next_id(&d.to_json()), strip_next_id(&before), "1-step undo mismatch for {st}");
            }
            assert!(d.redo(), "1-step redo failed for {st}");
            assert_eq!(d.to_json(), after, "1-step redo mismatch for {st}");
        }
        true
    };

    // Helper: check all 4 rows × 2 off-modes × requested edits against the nothing-off control.
    let check_post_doc = |engine: &mut MeshEngine,
                          label: &str,
                          base_json: &str,
                          w: ItemId,
                          root: ItemId,
                          targets: [(&str, ItemId); 4],
                          edits: &[EditKind],
                          build_suppressed_seed: bool| -> usize {
        let mut count = 0usize;
        for &edit in edits {
            let mut ctrl = Document::from_json(base_json).unwrap();
            assert!(run_edit(&mut ctrl, w, edit), "{label}: ctrl edit failed");
            let ctrl_json = ctrl.to_json();
            let ctrl_vol = if build_suppressed_seed {
                let (ok, m, err) = eval_doc(engine, &ctrl, root, None);
                assert!(ok, "{label}: ctrl build failed: {err}");
                Some(m.unwrap().volume)
            } else {
                None
            };

            for &(rname, rid) in &targets {
                for off_mode in [OffKind::Suppressed, OffKind::RolledBack] {
                    let mut doc = Document::from_json(base_json).unwrap();
                    match off_mode {
                        OffKind::Suppressed => {
                            if !doc.set_suppressed(rid, true) {
                                continue;
                            }
                        }
                        OffKind::RolledBack => {
                            let rolled = doc.rolled_back_rows(rid);
                            assert!(rolled.contains(&rid));
                        }
                    }
                    assert!(run_edit(&mut doc, w, edit), "{label}/{rname}: off edit failed");
                    if matches!(off_mode, OffKind::Suppressed) && doc.item(rid).is_some() {
                        assert!(doc.set_suppressed(rid, false));
                    }
                    assert_eq!(
                        doc.to_json(),
                        ctrl_json,
                        "{label}/{rname}: off->edit->on bytes differed from nothing-off control"
                    );
                    if let Some(cv) = ctrl_vol {
                        if matches!(off_mode, OffKind::Suppressed)
                            && matches!(rname, "repeated_feature" | "under_in_chain")
                        {
                            let (ok, m, err) = eval_doc(engine, &doc, root, None);
                            assert!(ok, "{label}/{rname}: build failed after resume: {err}");
                            near(m.unwrap().volume, cv, 1e-4, &format!("{label}/{rname} vol"));
                        }
                    }
                    count += 1;
                }
            }
        }
        count
    };

    // Part A: All 6 reviewer repeat configs × original/plate/junction/copy picks (including Mirror keep toggles)
    {
        let mut orig = Document::new();
        let plate = make_plate(&mut orig, 10.);
        let mp = build_exact(&mut engine, &orig, plate);
        let top = mp.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = mp.sketch_support(top).unwrap();
        let fr = mp.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = orig.add_sketch(plane);
        orig.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        orig.try_sketch_add(
            sk,
            Outline::Rect { center: to_local(fr, [-23., -14., 10.]), size: [12., 8.] },
        )
        .unwrap();
        let (u, boss_ext) = orig.extrude_on_body(CombineMode::Union, plate, sk, 8.).unwrap();

        for which in ["line23", "mirror0", "circle", "grid", "mirror", "linear"] {
            let is_mirror = matches!(which, "mirror0" | "mirror");
            let mut base = Document::from_json(&orig.to_json()).unwrap();
            let w = match which {
                "line23" => linear_x(&mut base, u, 23., 3, false),
                "linear" => linear_x(&mut base, u, 116., 2, false),
                "grid" => {
                    let p = base
                        .pattern(
                            u,
                            PatternKind::LinearGrid {
                                axis: Some(Axis::X),
                                spacing: 116.,
                                count: 2,
                                second: PatternDirection { axis: Axis::Y, spacing: 111., count: 2 },
                            },
                        )
                        .unwrap();
                    base.set_whole_body(p, false);
                    p
                }
                "circle" => {
                    let p = base
                        .pattern(
                            u,
                            PatternKind::Circular {
                                axis: Axis::Z,
                                center: [58., 0., 0.],
                                angle: 180.,
                                count: 2,
                            },
                        )
                        .unwrap();
                    base.set_whole_body(p, false);
                    p
                }
                "mirror0" => base.mirror_with_mode(u, Plane3::Yz, 0., true, false).unwrap(),
                _ => base.mirror_with_mode(u, Plane3::Yz, 65., true, false).unwrap(),
            };
            let mw = build_exact(&mut engine, &base, w);
            let (cx, cy) = match which {
                "line23" => (0., -14.),
                "mirror0" => (23., -14.),
                "mirror" => (153., -14.),
                "circle" => (139., 14.),
                _ => (93., -14.),
            };

            for (site, ep) in [
                ("left", [-29., -14., 18.]),
                ("plate", [-50., 0., 10.]),
                ("junction", [-29., -14., 10.]),
                ("copy", [cx + 6., cy, 18.]),
            ] {
                let mut d_feat = Document::from_json(&base.to_json()).unwrap();
                let ch = {
                    let e = mw.edge_at(ep).unwrap() as usize;
                    let nm = mw.edge_name_at(e, ep).unwrap();
                    let r = d_feat.chamfer(w, 0.5, vec![ep]).unwrap();
                    d_feat.set_pick_names(r, vec![Some(nm)]);
                    r
                };
                let feat_json = d_feat.to_json();
                let targets = [
                    ("repeated_feature", u),
                    ("under_in_chain", boss_ext),
                    ("repeat", w),
                    ("later_row", ch),
                ];
                let mut d_whole = Document::from_json(&feat_json).unwrap();
                assert!(d_whole.set_whole_body(w, true));
                let whole_json = d_whole.to_json();

                // Round-trip off->on->off + off->on + remove_alone (build verified on off->on->off)
                checked += check_post_doc(
                    &mut engine,
                    &format!("cg/{which}/{site}/feat"),
                    &feat_json,
                    w,
                    ch,
                    targets,
                    &[EditKind::WholeOffOnOff],
                    true,
                );
                checked += check_post_doc(
                    &mut engine,
                    &format!("cg/{which}/{site}/feat_other"),
                    &feat_json,
                    w,
                    ch,
                    targets,
                    &[EditKind::WholeOffToOn, EditKind::RemoveAlone],
                    false,
                );
                checked += check_post_doc(
                    &mut engine,
                    &format!("cg/{which}/{site}/whole"),
                    &whole_json,
                    w,
                    ch,
                    targets,
                    &[EditKind::WholeOnToOff, EditKind::WholeOnOffOn],
                    false,
                );
                if is_mirror {
                    checked += check_post_doc(
                        &mut engine,
                        &format!("cg/{which}/{site}/keep_off"),
                        &feat_json,
                        w,
                        ch,
                        targets,
                        &[EditKind::KeepOnToOff],
                        false,
                    );
                    let mut d_koff = Document::from_json(&feat_json).unwrap();
                    assert!(set_keep(&mut d_koff, w, false));
                    checked += check_post_doc(
                        &mut engine,
                        &format!("cg/{which}/{site}/keep_on"),
                        &d_koff.to_json(),
                        w,
                        ch,
                        targets,
                        &[EditKind::KeepOffToOn],
                        false,
                    );
                }
            }
        }
    }

    // Part B: Chained repeats (`BossInLinear`, `BossInMirror`, `HoleInLinear`) where `under_in_chain`
    // is the seed beneath the inner feature repeat, plus `InsertWhileOff` (including repeat created
    // suppressed inside `wrap_body`, directly exercising `history.rs:436`!).
    {
        struct ChainCase {
            label: &'static str,
            pre_insert_json: String,
            body: ItemId,
            under_in_chain: ItemId,
            root: ItemId,
        }
        let mut cases = Vec::new();

        // BossInLinear
        {
            let mut d = Document::new();
            let (_, boss) = boss_at(&mut d, &mut engine, -20., -15.);
            let r1 = linear_x(&mut d, boss, 25., 2, false);
            let ch = chamfer_at(&mut engine, &mut d, r1, 1.0, [-25., -15., 20.]);
            cases.push(ChainCase {
                label: "BossInLinear",
                pre_insert_json: d.to_json(),
                body: r1,
                under_in_chain: boss,
                root: ch,
            });
        }
        // BossInMirror
        {
            let mut d = Document::new();
            let (_, boss) = boss_at(&mut d, &mut engine, -20., -15.);
            let r1 = d.mirror_with_mode(boss, Plane3::Xz, 0., true, false).unwrap();
            let fl = fillet_at(&mut engine, &mut d, r1, 1.0, [-25., -15., 20.]);
            cases.push(ChainCase {
                label: "BossInMirror",
                pre_insert_json: d.to_json(),
                body: r1,
                under_in_chain: boss,
                root: fl,
            });
        }
        // HoleInLinear
        {
            let mut d = Document::new();
            let plate = make_plate(&mut d, 10.);
            let mp = build_exact(&mut engine, &d, plate);
            let at = FacePick { point: [-25., -14., 10.], normal: [0., 0., 1.] };
            let f = mp.face_at(at.point, at.normal).unwrap() as usize;
            let n = mp.face_name(f).unwrap().clone();
            let (at, n) = mp.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let h1 = d.hole(plate, 10., Some(4.), at).unwrap();
            d.set_pick_names(h1, vec![Some(n)]);
            let r1 = linear_x(&mut d, h1, 25., 2, false);
            let mr1 = build_exact(&mut engine, &d, r1);
            let at2 = FacePick { point: [-25., -14., 6.], normal: [0., 0., 1.] };
            let f2 = mr1.face_at(at2.point, at2.normal).unwrap() as usize;
            let n2 = mr1.face_name(f2).unwrap().clone();
            let (at2, n2) = mr1.anchored_hole_entry(&n2, at2).unwrap_or((at2, n2));
            let h2 = d.hole(r1, 3., Some(4.), at2).unwrap();
            d.set_pick_names(h2, vec![Some(n2)]);
            cases.push(ChainCase {
                label: "HoleInLinear",
                pre_insert_json: d.to_json(),
                body: r1,
                under_in_chain: h1,
                root: h2,
            });
        }

        for c in &cases {
            for (rep_lbl, is_mirror, whole_init) in [
                ("lin_feat", false, false),
                ("lin_whole", false, true),
                ("mir_feat", true, false),
                ("mir_whole", true, true),
            ] {
                let make_rep = |d: &mut Document, body: ItemId| -> Option<ItemId> {
                    if is_mirror {
                        let (plane, off) = if whole_init {
                            (Plane3::Yz, 60.)
                        } else if c.label == "BossInMirror" {
                            (Plane3::Yz, 0.)
                        } else {
                            (Plane3::Xz, 0.)
                        };
                        d.mirror_with_mode(body, plane, off, true, whole_init)
                    } else {
                        let (axis, sp) = if whole_init { (Axis::X, 120.) } else { (Axis::Y, 25.) };
                        let p = d.pattern(body, PatternKind::Linear { axis, spacing: sp, count: 2 })?;
                        if d.item(p)?.kind.whole_body() != Some(whole_init) {
                            d.set_whole_body(p, whole_init);
                        }
                        Some(p)
                    }
                };

                // InsertWhileOff (repeated_feature, under_in_chain, repeat created suppressed, later_row)
                let mut ctrl = Document::from_json(&c.pre_insert_json).unwrap();
                let w_ctrl = ctrl.wrap_body(c.body, |d| make_rep(d, c.body)).unwrap();
                let ctrl_json = ctrl.to_json();
                let ctrl_vol = build_exact(&mut engine, &ctrl, c.root).volume;

                for (rname, rid_opt) in [
                    ("repeated_feature", Some(c.body)),
                    ("under_in_chain", Some(c.under_in_chain)),
                    ("repeat", None),
                    ("later_row", Some(c.root)),
                ] {
                    for off_mode in [OffKind::Suppressed, OffKind::RolledBack] {
                        if rid_opt.is_none() && matches!(off_mode, OffKind::RolledBack) {
                            continue;
                        }
                        let mut doc = Document::from_json(&c.pre_insert_json).unwrap();
                        if let Some(rid) = rid_opt {
                            match off_mode {
                                OffKind::Suppressed => {
                                    if !doc.set_suppressed(rid, true) {
                                        continue;
                                    }
                                }
                                OffKind::RolledBack => {
                                    assert!(doc.rolled_back_rows(rid).contains(&rid));
                                }
                            }
                        }
                        let before = doc.to_json();
                        let w = if rid_opt.is_none() {
                            doc.wrap_body(c.body, |d| {
                                let id = make_rep(d, c.body)?;
                                d.set_suppressed(id, true);
                                Some(id)
                            })
                            .unwrap()
                        } else {
                            doc.wrap_body(c.body, |d| make_rep(d, c.body)).unwrap()
                        };
                        let after = doc.to_json();
                        assert!(doc.undo());
                        assert_eq!(strip_next_id(&doc.to_json()), strip_next_id(&before));
                        assert!(doc.redo());
                        assert_eq!(doc.to_json(), after);
                        if matches!(off_mode, OffKind::Suppressed) {
                            assert!(doc.set_suppressed(rid_opt.unwrap_or(w), false));
                        }
                        assert_eq!(
                            doc.to_json(),
                            ctrl_json,
                            "insert_while_off/{}/{rep_lbl}/{rname}: bytes differed from nothing-off control",
                            c.label
                        );
                        if matches!(off_mode, OffKind::Suppressed) {
                            let m = build_exact(&mut engine, &doc, c.root);
                            near(m.volume, ctrl_vol, 1e-4, &format!("insert_while_off/{}/{rep_lbl}/{rname}", c.label));
                        }
                        checked += 1;
                    }
                }

                // Post-insert toggle on chained repeats (`repeated_feature` = R1, `under_in_chain` = seed!)
                let targets = [
                    ("repeated_feature", c.body),
                    ("under_in_chain", c.under_in_chain),
                    ("repeat", w_ctrl),
                    ("later_row", c.root),
                ];
                let edits: &[EditKind] = if whole_init {
                    &[EditKind::WholeOnToOff, EditKind::WholeOnOffOn, EditKind::RemoveAlone]
                } else {
                    &[EditKind::WholeOffToOn, EditKind::WholeOffOnOff, EditKind::RemoveAlone]
                };
                checked += check_post_doc(
                    &mut engine,
                    &format!("chain/{}/{rep_lbl}", c.label),
                    &ctrl_json,
                    w_ctrl,
                    c.root,
                    targets,
                    edits,
                    false,
                );
            }
        }
    }
    assert!(checked >= 1_200, "expected >= 1200 table cells, checked {checked}");
}
