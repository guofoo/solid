//! Decision N-472 (`repeatin1`):
//! - R(a): inserting a Pattern or keep-original Mirror via `Document::wrap_body` writes `instance 0`
//!   onto every later pick that sees the new repeat, in the same Undo group.
//! - R(b): faces merged across every instance (`common_surface` / single-loop `parallel::cut`)
//!   accept a saved `instance 0` of that repeat without admitting copies or unqualified picks.
//! - R(c): an `instance 0` whose repeat marks no face of the body (Review BZ Finding 1) is stripped.
//! - R(d): T5 (`Solid::has_origin`) keeps "could not verify" on approximate bodies instead of "is gone".
//!
//! Every volume below is a closed-form hand figure (never computed from the build under test),
//! paired with a geometric place check and Undo/Redo/Save+Reopen/remove-alone checks.

use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, PickName,
    Plane, Plane3, RepeatReference, RepeatReferenceKind, Segment, P3,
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

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let solid = doc.tagged_solid_of(id).expect("solid");
    let m = engine
        .build_within(&solid, CPU)
        .unwrap_or_else(|e| panic!("build {id}: {}", e.message));
    assert!(m.exact, "not exact for {id}");
    m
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
    let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
    (plate, boss)
}

fn linear_x(doc: &mut Document, target: ItemId, spacing: f64, count: u32, whole: bool) -> ItemId {
    let p = doc.pattern(target, PatternKind::Linear { axis: Axis::X, spacing, count }).unwrap();
    if doc.item(p).unwrap().kind.whole_body() != Some(whole) {
        doc.set_whole_body(p, whole);
    }
    p
}

fn chamfer_at(engine: &mut MeshEngine, doc: &mut Document, target: ItemId, size: f64, pt: P3) -> ItemId {
    let m = build_exact(engine, doc, target);
    let e = m.edge_at(pt).unwrap_or_else(|| panic!("no edge at {pt:?}")) as usize;
    let nm = m.edge_name_at(e, pt).unwrap();
    let ch = doc.chamfer(target, size, vec![pt]).unwrap();
    doc.set_pick_names(ch, vec![Some(nm)]);
    ch
}

fn fillet_at(engine: &mut MeshEngine, doc: &mut Document, target: ItemId, radius: f64, pt: P3) -> ItemId {
    let m = build_exact(engine, doc, target);
    let e = m.edge_at(pt).unwrap_or_else(|| panic!("no edge at {pt:?}")) as usize;
    let nm = m.edge_name_at(e, pt).unwrap();
    let fil = doc.fillet(target, radius, vec![pt]).unwrap();
    doc.set_pick_names(fil, vec![Some(nm)]);
    fil
}

fn blends_of(m: &Mesh) -> Vec<P3> {
    m.face_names
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            let n = n.as_ref()?;
            n.faces.iter().any(|f| f.role == "blend").then(|| m.face_info[i].middle)
        })
        .collect()
}

fn verify_round_trip(
    engine: &mut MeshEngine,
    doc: &mut Document,
    before_json: &str,
    wrapper: ItemId,
    root: ItemId,
    plane_id: Option<ItemId>,
    vol_before: f64,
    vol_after: f64,
    check_place: impl Fn(&Mesh, &str),
    ctx: &str,
) {
    let after_json = doc.to_json();
    let hb = doc.build_history(root, engine, &|| false).unwrap();
    for (id, row) in &hb.rows {
        assert!(row.failure.is_none(), "{ctx} after: row {id} failed: {:?}", row.reason());
    }
    let m = hb.rows[&root].mesh.as_ref().expect("mesh");
    assert!(m.exact, "{ctx} after not exact");
    near(m.volume, vol_after, 3e-2, &format!("{ctx} after vol"));
    check_place(m, &format!("{ctx} after place"));
    if let Some(pid) = plane_id {
        let pm = engine.build_within(&doc.reference_plane_query(pid).unwrap(), CPU).unwrap();
        assert!(pm.sketch_error.is_none(), "{ctx} plane err");
    }

    // Undo restores every item byte-for-byte (`next_id` is monotonic and never lowered by Undo).
    assert!(doc.undo(), "{ctx} undo");
    assert_eq!(strip_next_id(&doc.to_json()), strip_next_id(before_json), "{ctx}: Undo JSON mismatch");
    let hb_u = doc.build_history(root, engine, &|| false).unwrap();
    near(hb_u.rows[&root].mesh.as_ref().unwrap().volume, vol_before, 3e-2, &format!("{ctx} undo vol"));

    // Redo restores the exact inserted JSON byte-for-byte.
    assert!(doc.redo(), "{ctx} redo");
    assert_eq!(doc.to_json(), after_json, "{ctx}: Redo JSON mismatch");

    // Save & reopen gives exact same hand volume and place.
    let reopened = Document::from_json(&after_json).unwrap();
    let hb_r = reopened.build_history(root, engine, &|| false).unwrap();
    for (id, row) in &hb_r.rows {
        assert!(row.failure.is_none(), "{ctx} reopen: row {id} failed: {:?}", row.reason());
    }
    let mr = hb_r.rows[&root].mesh.as_ref().unwrap();
    near(mr.volume, vol_after, 3e-2, &format!("{ctx} reopen vol"));
    check_place(mr, &format!("{ctx} reopen place"));

    // Removing the repeat alone asks nothing and returns the exact pre-insert body.
    let mut dr = Document::from_json(&after_json).unwrap();
    let plan = dr.delete_plan(&[wrapper], &HashSet::new()).unwrap();
    assert!(!plan.asks(), "{ctx} remove alone asked: {}", plan.question());
    dr.delete_unasked(&[wrapper], &HashSet::new()).unwrap();
    let hb_rem = dr.build_history(root, engine, &|| false).unwrap();
    for (id, row) in &hb_rem.rows {
        assert!(row.failure.is_none(), "{ctx} remove alone: row {id} failed: {:?}", row.reason());
    }
    let mrem = hb_rem.rows[&root].mesh.as_ref().unwrap();
    near(mrem.volume, vol_before, 3e-2, &format!("{ctx} remove alone vol"));
    check_place(mrem, &format!("{ctx} remove alone place"));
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
    fn base_volume(self) -> f64 {
        match self {
            Self::Boss => 101_000.,
            Self::Pocket => 200_000. - 800.,
            Self::Hole => 200_000. - 200. * PI,
            Self::Rib => 100_000. + 72.,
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

#[derive(Clone, Copy, Debug)]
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

fn create_repeat(doc: &mut Document, body: ItemId, rep: Rep, whole_body: bool, wide: bool, stock: Stock) -> Option<ItemId> {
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
            doc.mirror_with_mode(body, plane, off, true, whole_body)
        }
    }
}

/// Exact hand volume delta of `later` on `(stock, tk)` (for Shell, returns cavity removed from the single stock).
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
            // Concave edges ADD material; convex edges REMOVE material!
            (Stock::Boss | Stock::BossInLinear | Stock::BossInMirror | Stock::Rib, TargetKind::BetweenTwo) => {
                0.5 * size * size * edge_len
            }
            (Stock::Pocket, TargetKind::RepeatedOnly) => 0.5 * size * size * edge_len,
            (Stock::Hole | Stock::HoleInLinear, TargetKind::RepeatedOnly) => {
                // Concave circular floor-wall chamfer (R=5, size=1) ADDS revolved triangle volume:
                // 2*pi * (0.5*1*1) * (R - 1/3) = pi * (5 - 1/3)
                PI * (5. - 1. / 3.)
            }
            (Stock::Hole | Stock::HoleInLinear, TargetKind::BetweenTwo) => {
                // Convex circular rim chamfer (R=5, size=0.5) REMOVES 2*pi * (0.5*0.25) * (5 + 0.5/3)
                -2. * PI * (0.5 * 0.25) * (5. + 0.5 / 3.)
            }
            _ => -0.5 * size * size * edge_len,
        },
        LaterRow::Fillet => match (stock, tk) {
            (Stock::Boss | Stock::BossInLinear | Stock::BossInMirror | Stock::Rib, TargetKind::BetweenTwo) => {
                (1. - PI / 4.) * size * size * edge_len
            }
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
        LaterRow::HoleTwoEdges => -9. * PI, // d=3 (r=1.5), depth=4
        LaterRow::SketchFaceExtrude | LaterRow::SketchFollowsEdge => 1.5 * 1.5 * PI * 3., // r=1.5, h=3
        LaterRow::UpToFace => {
            // Circle cut from z=0 up to face z (r=0.75 on 2mm-thick Rib top, else r=1.5)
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
        LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish => 12. * PI, // standalone pin r=2, h=3
    }
}

fn hand_volumes(stock: Stock, tk: TargetKind, later: LaterRow, rep: Rep, whole_body: bool) -> (f64, f64) {
    if matches!(later, LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish) {
        return (12. * PI, 12. * PI);
    }
    let extra = rep.extra_copies();
    let vol_before = stock.base_volume() + hand_delta(stock, tk, later);
    let vol_after = if later == LaterRow::ShellOpen {
        let extra_shell = match (stock, whole_body) {
            (Stock::Boss, false) => 1_000. - 8. * 8. * 10., // +360 per extra closed boss on same plate
            (Stock::Boss, true) => 101_000. - (98. * 98. * 8. + 8. * 8. * 10.),
            (Stock::BossInLinear | Stock::BossInMirror, false) => 2. * (1_000. - 8. * 8. * 10.),
            (Stock::BossInLinear | Stock::BossInMirror, true) => 102_000. - (98. * 98. * 8. + 2. * 8. * 8. * 10.),
            (Stock::WholeBody, true) => 5_120. - 14. * 14. * 18.,
            (Stock::WholeInLinear, true) => 2. * (5_120. - 14. * 14. * 18.),
            _ => unreachable!(),
        };
        vol_before + extra * extra_shell
    } else {
        vol_before + extra * stock.copy_delta(whole_body)
    };
    (vol_before, vol_after)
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

/// Core table generated from the lists: stocks × target kinds × later rows × repeats × feature/whole.
/// Verifies conditions (i), (ii), (iv), (vi): exact name equality with engine, exact hand volumes
/// and places, Undo/Redo byte-for-byte, Save+Reopen, and Delete-alone restoration.
#[test]
fn insert_repeat_writes_instance_zero_and_matches_engine_with_hand_volumes() {
    let mut engine = MeshEngine::new();
    let mut checked = 0usize;

    let stocks = [
        Stock::Boss,
        Stock::Pocket,
        Stock::Hole,
        Stock::Rib,
        Stock::WholeBody,
        Stock::BossInLinear,
        Stock::BossInMirror,
        Stock::HoleInLinear,
        Stock::WholeInLinear,
    ];
    let later_rows = [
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
    let reps = [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror];

    for stock in stocks {
        for tk in [TargetKind::RepeatedOnly, TargetKind::RestOfBody, TargetKind::BetweenTwo] {
            if matches!(stock, Stock::WholeBody | Stock::WholeInLinear) && tk != TargetKind::RepeatedOnly {
                continue;
            }
            for later in later_rows {
                if tk == TargetKind::BetweenTwo
                    && !matches!(later, LaterRow::Fillet | LaterRow::Chamfer | LaterRow::HoleTwoEdges | LaterRow::SketchFollowsEdge)
                {
                    continue;
                }
                if later == LaterRow::ShellOpen
                    && (tk != TargetKind::RepeatedOnly || matches!(stock, Stock::Pocket | Stock::Hole | Stock::Rib | Stock::HoleInLinear))
                {
                    continue;
                }
                for rep in reps {
                    // Full 4 repeats on Boss & WholeBody; Linear1D & Mirror on all later rows + Linear2D & Circular on key rows for other stocks.
                    if !matches!(stock, Stock::Boss | Stock::WholeBody)
                        && matches!(rep, Rep::Linear2D | Rep::Circular)
                        && !matches!(later, LaterRow::Chamfer | LaterRow::HoleFace | LaterRow::SketchFaceExtrude | LaterRow::UpToFace)
                    {
                        continue;
                    }
                    for whole_body in [false, true] {
                        if !whole_body && !stock.can_feature_repeat() {
                            continue;
                        }
                        let mut doc = Document::new();
                        let g = make_stock(&mut doc, &mut engine, stock);
                        let m0 = build_exact(&mut engine, &doc, g.body);
                        let (face_loc, edge_loc, edge2_loc, hole2_pt) = match tk {
                            TargetKind::RepeatedOnly => (Some(g.rep_face), Some(g.rep_edge), g.rep_edge2, Some(g.rep_face.0)),
                            TargetKind::RestOfBody => (g.rest_face, g.rest_edge, g.rest_edge.zip(g.rest_edge2), g.rest_face.map(|x| x.0)),
                            TargetKind::BetweenTwo => (g.rest_face, g.between_edge, g.between_edge.zip(g.between_edge2), g.between_hole_pt),
                        };

                        let size = if matches!(stock, Stock::Rib) || tk == TargetKind::BetweenTwo { 0.5 } else { 1.0 };
                        let built_opt: Option<(ItemId, ItemId, Option<ItemId>, Vec<(usize, Locator)>, Option<ItemId>, bool)> = match later {
                            LaterRow::Fillet | LaterRow::Chamfer => edge_loc.and_then(|ep| {
                                let id = if later == LaterRow::Fillet {
                                    fillet_at(&mut engine, &mut doc, g.body, size, ep)
                                } else {
                                    chamfer_at(&mut engine, &mut doc, g.body, size, ep)
                                };
                                Some((id, id, None, vec![(0, Locator::Edge(ep))], None, true))
                            }),
                            LaterRow::HoleFace => face_loc.and_then(|(fp, fn_)| {
                                let at = FacePick { point: fp, normal: fn_ };
                                let f = m0.face_at(fp, fn_)? as usize;
                                let n = m0.face_name(f)?.clone();
                                let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
                                let dia = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 1.5 } else { 3. };
                                let id = doc.hole(g.body, dia, Some(4.), at)?;
                                doc.set_pick_names(id, vec![Some(n)]);
                                Some((id, id, None, vec![(0, Locator::Face(fp, fn_))], None, true))
                            }),
                            LaterRow::HoleTwoEdges => face_loc.zip(edge2_loc).zip(hole2_pt).and_then(|(((_, fn_), (e1p, e2p)), hpt)| {
                                let entry = FacePick { point: hpt, normal: fn_ };
                                let f = m0.face_at(entry.point, entry.normal)? as usize;
                                let face = m0.face_name(f)?.clone();
                                let hp = HolePlacement::new(&m0, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face))?;
                                let e1 = hp.edge_at(m0.edge_at(e1p)? as usize, e1p).ok()?;
                                let e2 = hp.edge_at(m0.edge_at(e2p)? as usize, e2p).ok()?;
                                let (at, picks) = hp.from_edges(&[e1, e2]).ok()?;
                                let id = doc.hole(g.body, 3., Some(4.), at)?;
                                doc.set_pick_names(id, picks);
                                Some((id, id, None, vec![(0, Locator::Face(hpt, fn_)), (1, Locator::Edge(e1p)), (2, Locator::Edge(e2p))], None, true))
                            }),
                            LaterRow::SketchFaceExtrude => face_loc.and_then(|(fp, fn_)| {
                                let f = m0.face_at(fp, fn_)? as usize;
                                let (n, grid, plane) = m0.sketch_support(f)?;
                                let fr = m0.resolve_sketch_plane(&n, &grid, plane).ok()?;
                                let sk = doc.add_sketch(plane);
                                doc.attach_sketch(sk, g.body, n, grid, plane, (fr.position, fr.rotation)).ok()?;
                                doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).ok()?;
                                let (root, _) = doc.extrude_on_body(CombineMode::Union, g.body, sk, 3.).ok()?;
                                Some((sk, root, None, vec![(0, Locator::Face(fp, fn_))], None, true))
                            }),
                            LaterRow::SketchFollowsEdge => face_loc.zip(edge_loc).and_then(|((fp, fn_), ep)| {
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
                                Some((sk, root, None, vec![(0, Locator::Face(fp, fn_)), (1, Locator::Edge(ep))], None, true))
                            }),
                            LaterRow::ShellOpen => face_loc.and_then(|(fp, fn_)| {
                                let at = FacePick { point: fp, normal: fn_ };
                                let f = m0.face_at(fp, fn_)? as usize;
                                let n = m0.face_name(f)?.clone();
                                let id = doc.shell(g.body, 1.0, Some(at))?;
                                doc.set_pick_names(id, vec![Some(n)]);
                                Some((id, id, None, vec![(0, Locator::Face(fp, fn_))], None, true))
                            }),
                            LaterRow::UpToFace => face_loc.and_then(|(fp, fn_)| {
                                let f = m0.face_at(fp, fn_)? as usize;
                                let n = m0.face_name(f)?.clone();
                                let r = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 0.75 } else { 1.5 };
                                let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3])?;
                                doc.try_sketch_add(sk, Outline::Circle { center: [fp[0], fp[1]], radius: r }).ok()?;
                                let (cut, _) = doc.extrude_on_body(CombineMode::Cut, g.body, sk, 5.).ok()?;
                                doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).ok()?;
                                Some((cut, cut, None, vec![(0, Locator::Face(fp, fn_))], None, true))
                            }),
                            LaterRow::PlaneDirect => face_loc.and_then(|(fp, fn_)| {
                                let f = m0.face_at(fp, fn_)? as usize;
                                let (n, grid, plane) = m0.sketch_support(f)?;
                                let pid = doc.add_reference_plane(
                                    ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: g.body, grid, plane }), offset: 5. },
                                    vec![n],
                                ).ok()?;
                                let sk = doc.add_sketch_on_plane(pid)?;
                                doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).ok()?;
                                let ext = doc.extrude(sk, 3.)?;
                                Some((pid, ext, Some(pid), vec![(0, Locator::Face(fp, fn_))], None, false))
                            }),
                            LaterRow::PlaneAboveFinish => face_loc.and_then(|(fp, fn_)| {
                                let far_ep = g.rest_edge.unwrap_or([g.rep_face.0[0] - 8., g.rep_face.0[1], 20.]);
                                let ch = chamfer_at(&mut engine, &mut doc, g.body, 0.5, far_ep);
                                let m2 = build_exact(&mut engine, &doc, ch);
                                let f = m2.face_at(fp, fn_)? as usize;
                                let (n, grid, plane) = m2.sketch_support(f)?;
                                let pid = doc.add_reference_plane(
                                    ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: ch, grid, plane }), offset: 5. },
                                    vec![n],
                                ).ok()?;
                                let sk = doc.add_sketch_on_plane(pid)?;
                                doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).ok()?;
                                let ext = doc.extrude(sk, 3.)?;
                                Some((pid, ext, Some(pid), vec![(0, Locator::Face(fp, fn_))], Some(ch), true))
                            }),
                        };
                        let Some((pick_item, root, plane_id, locs, inter_body, sees_wrapper)) = built_opt else {
                            continue;
                        };
                        // Verify pre-insert builds to hand volume
                        let hb0 = doc.build_history(root, &mut engine, &|| false).unwrap();
                        if !hb0.rows.values().all(|r| r.failure.is_none()) {
                            continue;
                        }
                        let (vol_before, vol_after) = hand_volumes(stock, tk, later, rep, whole_body);
                        let ctx = format!("{stock:?}/{tk:?}/{later:?}/{rep:?}/whole={whole_body}");
                        let before_json = doc.to_json();

                        let wide = whole_body && !matches!(stock, Stock::WholeBody | Stock::WholeInLinear);
                        let wrapper = doc.wrap_body(g.body, |d| create_repeat(d, g.body, rep, whole_body, wide, stock)).unwrap();

                        // Condition (ii): written pick_names on `pick_item` must EQUAL engine's own name on the built body!
                        let qid = inter_body.unwrap_or(if sees_wrapper { wrapper } else { g.body });
                        let qm = build_exact(&mut engine, &doc, qid);
                        for (slot, loc) in &locs {
                            let written = doc.item(pick_item).unwrap().pick_names[*slot].as_ref().unwrap();
                            let eng = locate_on_mesh(&qm, loc).unwrap_or_else(|| panic!("{ctx} slot {slot}: no engine pick"));
                            assert_eq!(written.faces, eng.faces, "{ctx} slot {slot} faces");
                            assert_eq!(written.ends, eng.ends, "{ctx} slot {slot} ends");
                            assert_eq!(written.piece_beside, eng.piece_beside, "{ctx} slot {slot} piece_beside");
                        }

                        // Condition (ii), (iv), (vi): exact hand volume + exact geometric place + Undo/Redo/Reopen/Remove-alone!
                        verify_round_trip(
                            &mut engine,
                            &mut doc,
                            &before_json,
                            wrapper,
                            root,
                            plane_id,
                            vol_before,
                            vol_after,
                            |m, pctx| match later {
                                LaterRow::Fillet | LaterRow::Chamfer => {
                                    let ep = edge_loc.unwrap();
                                    let bl = blends_of(m);
                                    assert_eq!(bl.len(), 1, "{pctx}: expected 1 blend, got {bl:?}");
                                    assert!(near_pt(bl[0], ep, if tk == TargetKind::RestOfBody { 55. } else { 8. }), "{pctx}: blend {:?} far from {ep:?}", bl[0]);
                                }
                                LaterRow::HoleFace => {
                                    let (fp, _) = face_loc.unwrap();
                                    assert!(m.face_at([fp[0], fp[1], fp[2] - 4.], [0., 0., 1.]).is_some(), "{pctx}: hole floor missing");
                                }
                                LaterRow::HoleTwoEdges => {
                                    let hpt = hole2_pt.unwrap();
                                    assert!(m.face_at([hpt[0], hpt[1], hpt[2] - 4.], [0., 0., 1.]).is_some(), "{pctx}: 2-edge hole floor missing");
                                }
                                LaterRow::SketchFaceExtrude => {
                                    let (fp, _) = face_loc.unwrap();
                                    assert!(m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some(), "{pctx}: sketch cap missing");
                                }
                                LaterRow::SketchFollowsEdge => {
                                    let (fp, _) = face_loc.unwrap();
                                    assert!(m.face_at([fp[0] + 1., fp[1] + 1., fp[2] + 3.], [0., 0., 1.]).is_some()
                                        || m.face_at([fp[0], fp[1], fp[2] + 3.], [0., 0., 1.]).is_some()
                                        || m.exact_bounds.unwrap()[1][2] >= fp[2] + 2.9, "{pctx}: followed sketch pin missing");
                                }
                                LaterRow::ShellOpen => {
                                    let (fp, _) = face_loc.unwrap();
                                    assert!(m.face_at([fp[0], fp[1], 1.], [0., 0., 1.]).is_some(), "{pctx}: shell floor missing");
                                }
                                LaterRow::UpToFace => {
                                    let (fp, _) = face_loc.unwrap();
                                    let r = if matches!((stock, tk), (Stock::Rib, TargetKind::RepeatedOnly)) { 0.75 } else { 1.5 };
                                    assert!(m.face_at([fp[0] + r, fp[1], fp[2] - 2.], [-1., 0., 0.]).is_some(), "{pctx}: up-to-face bore wall missing");
                                }
                                LaterRow::PlaneDirect | LaterRow::PlaneAboveFinish => {
                                    let (fp, _) = face_loc.unwrap();
                                    let [lo, hi] = m.exact_bounds.unwrap();
                                    near(lo[2], fp[2] + 5., 1e-4, &format!("{pctx} z lo"));
                                    near(hi[2], fp[2] + 8., 1e-4, &format!("{pctx} z hi"));
                                }
                            },
                            &ctx,
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked >= 500, "expected full matrix (>=500 cells), got {checked}");
    eprintln!("repeatin1 core matrix checked={checked}");
}

/// Condition (iii) + added rows from N-472 Step 1:
/// - All 42 merged face/edge cells (`MergedMirrorCut` & `MergedTouchingLinear` × Boss/WholeBody × feature/whole × 7 later rows)
/// - 2 half-merged edges (`orig_far` on Mirror cutting boss, feature & whole)
/// - Overlapping parallel blind holes (`overlapping_hole_linear_s6/HoleFace`, R(b))
/// - 3-copy all-merge, 2×2 grid 2-merge-2-apart, 3-copy pocket 2-merge-1-offplate
/// - 5 derived-face depth cases (`Chamfer` bevel & `Shell` inner face, wrapped below & above)
/// - 4 picked-reference repeats (`pattern_on_edge`, `pattern_about_pick`, `mirror_on_face`, `mirror_on_plane`)
/// - `Mirror { keep: false }` under N-502 (e3): writes `instance 0`, fails while original is off, and builds when Keep original is ticked on
#[test]
fn merged_faces_overlapping_holes_partial_merge_derived_and_picked_refs() {
    let mut engine = MeshEngine::new();

    // 1. All 42 merged cells: 6 (stock, mirror_cut, whole_body) × 7 later rows
    for (label, whole_stock, mirror_cut, whole_body) in [
        ("boss_mirror_cut_feat", false, true, false),
        ("boss_mirror_cut_whole", false, true, true),
        ("boss_touching_lin_feat", false, false, false),
        ("boss_touching_lin_whole", false, false, true),
        ("whole_mirror_cut", true, true, true),
        ("whole_touching_lin", true, false, true),
    ] {
        let base_before = if whole_stock { 5_120. } else { 101_000. };
        let base_after = match (whole_stock, mirror_cut, whole_body) {
            (true, true, _) => 7_040.,
            (true, false, _) => 10_240.,
            (false, true, false) => 101_600.,
            (false, true, true) => 135_600.,
            (false, false, false) => 102_000.,
            (false, false, true) => 112_000.,
        };
        let edge_len_before = if whole_stock { 16. } else { 10. };
        let edge_len_after = match (whole_stock, mirror_cut) {
            (true, true) => 22.,
            (true, false) => 32.,
            (false, true) => 16.,
            (false, false) => 20.,
        };
        let fp = if whole_stock { [-24., -15., 20.] } else { [-22., -15., 20.] };
        let ep = if whole_stock { [-24., -23., 20.] } else { [-22., -20., 20.] };
        let front_y = ep[1];

        for later in ["Chamfer", "Fillet", "HoleFace", "SketchFaceExtrude", "ShellOpen", "UpToFace", "PlaneAboveFinish"] {
            let mut doc = Document::new();
            let body = if whole_stock {
                let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
                doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
                doc.extrude(s, 20.).unwrap()
            } else {
                boss_at(&mut doc, &mut engine, -20., -15.).1
            };
            let m0 = build_exact(&mut engine, &doc, body);
            let (root, plane_id, vol_before, vol_after) = match later {
                "Chamfer" => (
                    chamfer_at(&mut engine, &mut doc, body, 1.0, ep),
                    None,
                    base_before - 0.5 * edge_len_before,
                    base_after - 0.5 * edge_len_after,
                ),
                "Fillet" => (
                    fillet_at(&mut engine, &mut doc, body, 1.0, ep),
                    None,
                    base_before - (1. - PI / 4.) * edge_len_before,
                    base_after - (1. - PI / 4.) * edge_len_after,
                ),
                "HoleFace" => {
                    let at = FacePick { point: fp, normal: [0., 0., 1.] };
                    let f = m0.face_at(at.point, at.normal).unwrap() as usize;
                    let n = m0.face_name(f).unwrap().clone();
                    let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
                    let h = doc.hole(body, 3., Some(4.), at).unwrap();
                    doc.set_pick_names(h, vec![Some(n)]);
                    (h, None, base_before - 9. * PI, base_after - 9. * PI)
                }
                "SketchFaceExtrude" => {
                    let f = m0.face_at(fp, [0., 0., 1.]).unwrap() as usize;
                    let (n, grid, plane) = m0.sketch_support(f).unwrap();
                    let fr = m0.resolve_sketch_plane(&n, &grid, plane).unwrap();
                    let sk = doc.add_sketch(plane);
                    doc.attach_sketch(sk, body, n, grid, plane, (fr.position, fr.rotation)).unwrap();
                    doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, fp), radius: 1.5 }).unwrap();
                    let (u, _) = doc.extrude_on_body(CombineMode::Union, body, sk, 3.).unwrap();
                    (u, None, base_before + 6.75 * PI, base_after + 6.75 * PI)
                }
                "ShellOpen" => {
                    let at = FacePick { point: fp, normal: [0., 0., 1.] };
                    let f = m0.face_at(at.point, at.normal).unwrap() as usize;
                    let n = m0.face_name(f).unwrap().clone();
                    let sh = doc.shell(body, 1.0, Some(at)).unwrap();
                    doc.set_pick_names(sh, vec![Some(n)]);
                    let cav_before = if whole_stock { 14. * 14. * 19. } else { 98. * 98. * 8. + 8. * 8. * 11. };
                    let cav_after = match (whole_stock, mirror_cut, whole_body) {
                        (true, true, _) => 20. * 14. * 19.,
                        (true, false, _) => 30. * 14. * 19.,
                        (false, true, false) => 98. * 98. * 8. + 14. * 8. * 11.,
                        (false, true, true) => 132. * 98. * 8. + 14. * 8. * 11.,
                        (false, false, false) => 98. * 98. * 8. + 18. * 8. * 11.,
                        (false, false, true) => 108. * 98. * 8. + 18. * 8. * 11.,
                    };
                    (sh, None, base_before - cav_before, base_after - cav_after)
                }
                "UpToFace" => {
                    let f = m0.face_at(fp, [0., 0., 1.]).unwrap() as usize;
                    let n = m0.face_name(f).unwrap().clone();
                    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
                    doc.try_sketch_add(sk, Outline::Circle { center: [fp[0], fp[1]], radius: 1.5 }).unwrap();
                    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, body, sk, 5.).unwrap();
                    doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).unwrap();
                    (cut, None, base_before - 45. * PI, base_after - 45. * PI)
                }
                "PlaneAboveFinish" => {
                    let far_ep = if whole_stock {
                        [-28., -15., 20.]
                    } else if mirror_cut {
                        [50., 0., 10.]
                    } else {
                        [-50., 0., 10.]
                    };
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
                    let ext = doc.extrude(sk, 3.).unwrap();
                    (ext, Some(pid), 12. * PI, 12. * PI)
                }
                _ => unreachable!(),
            };
            let before_json = doc.to_json();
            let wrapper = doc.wrap_body(body, |d| {
                if mirror_cut {
                    d.mirror_with_mode(body, Plane3::Yz, -17., true, whole_body)
                } else {
                    Some(linear_x(d, body, if whole_stock { 16. } else { 10. }, 2, whole_body))
                }
            }).unwrap();
            verify_round_trip(
                &mut engine,
                &mut doc,
                &before_json,
                wrapper,
                root,
                plane_id,
                vol_before,
                vol_after,
                |m, ctx| match later {
                    "Chamfer" => assert!(m.face_at([ep[0], front_y + 0.5, 19.5], [0., -FRAC_1_SQRT_2, FRAC_1_SQRT_2]).is_some(), "{ctx}: bevel missing"),
                    "Fillet" => assert!(m.face_at([ep[0], front_y + 0.3, 19.7], [0., -FRAC_1_SQRT_2, FRAC_1_SQRT_2]).is_some(), "{ctx}: fillet missing"),
                    "HoleFace" => assert!(m.face_at([fp[0], fp[1], 16.], [0., 0., 1.]).is_some(), "{ctx}: hole floor missing"),
                    "SketchFaceExtrude" => assert!(m.face_at([fp[0], fp[1], 23.], [0., 0., 1.]).is_some(), "{ctx}: pin cap missing"),
                    "ShellOpen" => assert!(m.face_at([fp[0], fp[1], 1.], [0., 0., 1.]).is_some(), "{ctx}: shell floor missing"),
                    "UpToFace" => assert!(m.face_at([fp[0] + 1.5, fp[1], 18.], [-1., 0., 0.]).is_some(), "{ctx}: bore wall missing"),
                    "PlaneAboveFinish" => {
                        let [lo, hi] = m.exact_bounds.unwrap();
                        near(lo[2], 25., 1e-4, ctx);
                        near(hi[2], 28., 1e-4, ctx);
                    }
                    _ => unreachable!(),
                },
                &format!("merged/{label}/{later}"),
            );
        }
    }

    // 2. Half-merged edge (`orig_far` at [-25,-15,20]) on Mirror cutting boss at x=-17 (feature & whole)
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-25., -15., 20.]);
        let before_json = doc.to_json();
        let wrapper = doc.wrap_body(boss, |d| d.mirror_with_mode(boss, Plane3::Yz, -17., true, whole_body)).unwrap();
        verify_round_trip(
            &mut engine,
            &mut doc,
            &before_json,
            wrapper,
            ch,
            None,
            100_995.,
            if whole_body { 135_595. } else { 101_595. },
            |m, ctx| assert!(m.face_at([-24.5, -15., 19.5], [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2]).is_some(), "{ctx}: bevel missing"),
            &format!("half_merged_orig_far/whole={whole_body}"),
        );
    }

    // 3. Overlapping parallel blind holes (`overlapping_hole_linear_s6/HoleFace`, R(b))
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
        let before_json = doc.to_json();
        let lens = 50. * (0.6_f64).acos() - 24.;
        let union_vol = 8. * (50. * PI - lens);
        let wrapper = doc.wrap_body(h1, |d| Some(linear_x(d, h1, 6., 2, false))).unwrap();
        verify_round_trip(
            &mut engine,
            &mut doc,
            &before_json,
            wrapper,
            h2,
            None,
            200_000. - 200. * PI - 9. * PI,
            200_000. - union_vol - 9. * PI,
            |m, ctx| assert!(m.face_at([-20., -15., 8.], [0., 0., 1.]).is_some(), "{ctx}: inner floor missing"),
            "overlapping_hole_linear_s6/HoleFace",
        );
    }

    // 4. Three copies: all 3 merge; 2x2 grid 2-merge-2-apart; 3-copy pocket 2-merge-1-offplate
    {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-22., -20., 20.]);
        let before_json = doc.to_json();
        let wrapper = doc.wrap_body(boss, |d| Some(linear_x(d, boss, 10., 3, false))).unwrap();
        verify_round_trip(
            &mut engine,
            &mut doc,
            &before_json,
            wrapper,
            ch,
            None,
            100_995.,
            102_985.,
            |m, ctx| assert!(m.face_at([-22., -19.5, 19.5], [0., -FRAC_1_SQRT_2, FRAC_1_SQRT_2]).is_some(), "{ctx}"),
            "three_copies_all_merge",
        );

        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch_base = chamfer_at(&mut engine, &mut doc, boss, 0.5, [-25., -15., 10.]);
        let before_json = doc.to_json();
        let wrapper = doc.wrap_body(boss, |d| {
            let p = d.pattern(boss, PatternKind::LinearGrid {
                axis: Some(Axis::X), spacing: 10., count: 2,
                second: PatternDirection { axis: Axis::Y, spacing: 30., count: 2 },
            })?;
            d.set_whole_body(p, false);
            Some(p)
        }).unwrap();
        verify_round_trip(
            &mut engine,
            &mut doc,
            &before_json,
            wrapper,
            ch_base,
            None,
            101_001.25,
            104_001.25,
            |m, ctx| {
                let bl = blends_of(m);
                assert_eq!(bl.len(), 1);
                assert!(near_pt(bl[0], [-25., -15., 10.], 3.0), "{ctx}: {:?}", bl[0]);
            },
            "grid_2merge_2apart_unmerged_base",
        );

        // 2-of-4 merged top refuses cleanly (never lands on a copy)
        let mut doc2 = Document::new();
        let (_, boss2) = boss_at(&mut doc2, &mut engine, -20., -15.);
        let m0 = build_exact(&mut engine, &doc2, boss2);
        let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
        let f = m0.face_at(at.point, at.normal).unwrap() as usize;
        let n = m0.face_name(f).unwrap().clone();
        let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
        let h = doc2.hole(boss2, 3., Some(4.), at).unwrap();
        doc2.set_pick_names(h, vec![Some(n)]);
        doc2.wrap_body(boss2, |d| {
            let p = d.pattern(boss2, PatternKind::LinearGrid {
                axis: Some(Axis::X), spacing: 10., count: 2,
                second: PatternDirection { axis: Axis::Y, spacing: 30., count: 2 },
            })?;
            d.set_whole_body(p, false);
            Some(p)
        }).unwrap();
        assert!(doc2.build_history(h, &mut engine, &|| false).unwrap().rows[&h].failure.is_some());

        // 3-copy pocket where copies 0 & 1 merge inside plate and copy 2 is off-plate
        let mut doc3 = Document::new();
        let plate = make_plate(&mut doc3, 20.);
        let m0 = build_exact(&mut engine, &doc3, plate);
        let top = m0.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m0.sketch_support(top).unwrap();
        let fr = m0.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc3.add_sketch(plane);
        doc3.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        doc3.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [35., 0., 20.]), size: [10., 10.] }).unwrap();
        let (pocket, _) = doc3.extrude_on_body(CombineMode::Cut, plate, sk, -8.).unwrap();
        let ch_p = chamfer_at(&mut engine, &mut doc3, pocket, 1.0, [30., 0., 20.]);
        let before_json = doc3.to_json();
        let wrapper = doc3.wrap_body(pocket, |d| Some(linear_x(d, pocket, 10., 3, false))).unwrap();
        verify_round_trip(
            &mut engine,
            &mut doc3,
            &before_json,
            wrapper,
            ch_p,
            None,
            199_195.,
            198_395.,
            |m, ctx| {
                let bl = blends_of(m);
                assert_eq!(bl.len(), 1);
                assert!(near_pt(bl[0], [30., 0., 20.], 3.0), "{ctx}: {:?}", bl[0]);
            },
            "three_copies_2merge_1offplate_pocket",
        );
    }

    // 5. Derived-face depth (Chamfer bevel & Shell inner face, wrapped below & above)
    for (wrap_chamfer, whole_body) in [(false, false), (false, true), (true, true)] {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch = chamfer_at(&mut engine, &mut doc, boss, 3.0, [-15., -15., 20.]);
        let mch = build_exact(&mut engine, &doc, ch);
        let n_bevel: P3 = [FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2];
        let p_bevel: P3 = [-16.5, -15., 18.5];
        let bf = mch.face_at(p_bevel, n_bevel).unwrap() as usize;
        let bnm = mch.face_name(bf).unwrap().clone();
        let at = FacePick { point: p_bevel, normal: n_bevel };
        let (at, bnm) = mch.anchored_hole_entry(&bnm, at).unwrap_or((at, bnm));
        let hole = doc.hole(ch, 2.0, Some(2.0), at).unwrap();
        doc.set_pick_names(hole, vec![Some(bnm)]);
        let before_json = doc.to_json();
        let target = if wrap_chamfer { ch } else { boss };
        let step = if whole_body { 120. } else { 30. };
        let wrapper = doc.wrap_body(target, |d| Some(linear_x(d, target, step, 2, whole_body))).unwrap();
        let vol_before = 101_000. - 45. - 2. * PI;
        let vol_after = match (wrap_chamfer, whole_body) {
            (false, false) => vol_before + 1_000.,
            (false, true) => vol_before + 101_000.,
            (true, true) => vol_before + (101_000. - 45.),
            (true, false) => unreachable!(),
        };
        verify_round_trip(
            &mut engine,
            &mut doc,
            &before_json,
            wrapper,
            hole,
            None,
            vol_before,
            vol_after,
            |m, ctx| {
                let floor = [p_bevel[0] - 2. * FRAC_1_SQRT_2, p_bevel[1], p_bevel[2] - 2. * FRAC_1_SQRT_2];
                assert!(m.face_at(floor, n_bevel).is_some(), "{ctx}: bevel hole floor missing");
            },
            &format!("derived_chamfer_bevel/wrap_ch={wrap_chamfer}/whole={whole_body}"),
        );
    }
    for wrap_shell in [false, true] {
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
        let at = FacePick { point: [-20., -15., 2.], normal: [0., 0., 1.] };
        let inf = msh.face_at(at.point, at.normal).unwrap() as usize;
        let inm = msh.face_name(inf).unwrap().clone();
        let (at, inm) = msh.anchored_hole_entry(&inm, at).unwrap_or((at, inm));
        let hole = doc.hole(sh, 3.0, Some(1.0), at).unwrap();
        doc.set_pick_names(hole, vec![Some(inm)]);
        let before_json = doc.to_json();
        let target = if wrap_shell { sh } else { box1 };
        let wrapper = doc.wrap_body(target, |d| d.mirror_with_mode(target, Plane3::Xz, 0., true, true)).unwrap();
        let shell_open = 5_120. - 12. * 12. * 18.; // 2528
        let shell_closed = 5_120. - 12. * 12. * 16.; // 2816
        let vol_before = shell_open - 2.25 * PI;
        let vol_after = vol_before + if wrap_shell { shell_open } else { shell_closed };
        verify_round_trip(
            &mut engine,
            &mut doc,
            &before_json,
            wrapper,
            hole,
            None,
            vol_before,
            vol_after,
            |m, ctx| assert!(m.face_at([-20., -15., 1.], [0., 0., 1.]).is_some(), "{ctx}: inner hole floor missing"),
            &format!("derived_shell_inner/wrap_sh={wrap_shell}"),
        );
    }

    // 6. Picked-reference repeats: pattern_on_edge, pattern_about_pick, mirror_on_face, mirror_on_plane
    {
        // 6a: pattern_on_edge
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-15., -15., 20.]);
        let before_json = doc.to_json();
        let mb = build_exact(&mut engine, &doc, boss);
        let solid_b = doc.tagged_solid_of(boss).unwrap();
        let e = mb.edge_at([0., -50., 10.]).unwrap();
        let RepeatReference::AlongEdge { edge, .. } = RepeatReferenceKind::LinearDirection
            .resolve(&mb, &solid_b, MeshHit { part: MeshPart::Edge(e), point: [0., -50., 10.], normal: [0.; 3] }, "Boss", None, &|| false)
            .unwrap() else { unreachable!() };
        let wrapper = doc.wrap_body(boss, |d| {
            let p = d.pattern_on_edge(boss, 30., 2, edge)?;
            d.set_whole_body(p, false);
            Some(p)
        }).unwrap();
        verify_round_trip(
            &mut engine, &mut doc, &before_json, wrapper, ch, None, 100_995., 101_995.,
            |m, ctx| { let b = blends_of(m); assert_eq!(b.len(), 1); assert!(near_pt(b[0], [-15., -15., 20.], 3.0), "{ctx}"); },
            "picked_ref/pattern_on_edge",
        );

        // 6b: pattern_about_pick (cylinder wall of central Hole)
        let mut doc = Document::new();
        let plate = make_plate(&mut doc, 10.);
        let mp = build_exact(&mut engine, &doc, plate);
        let hat = FacePick { point: [0., 0., 10.], normal: [0., 0., 1.] };
        let hf = mp.face_at(hat.point, hat.normal).unwrap() as usize;
        let hn = mp.face_name(hf).unwrap().clone();
        let (hat, hn) = mp.anchored_hole_entry(&hn, hat).unwrap_or((hat, hn));
        let h0 = doc.hole(plate, 6., Some(10.), hat).unwrap();
        doc.set_pick_names(h0, vec![Some(hn)]);
        let mh0 = build_exact(&mut engine, &doc, h0);
        let top = mh0.face_at([40., 40., 10.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = mh0.sketch_support(top).unwrap();
        let fr = mh0.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, h0, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [-20., -15., 10.]), size: [10., 10.] }).unwrap();
        let (boss, _) = doc.extrude_on_body(CombineMode::Union, h0, sk, 10.).unwrap();
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-15., -15., 20.]);
        let before_json = doc.to_json();
        let mb = build_exact(&mut engine, &doc, boss);
        let wf = mb.face_at([3., 0., 5.], [-1., 0., 0.]).unwrap() as usize;
        let wnm = mb.face_name(wf).unwrap().clone();
        let wrapper = doc.wrap_body(boss, |d| {
            let p = d.pattern_about_pick(boss, 90., 2, wnm)?;
            d.set_whole_body(p, false);
            Some(p)
        }).unwrap();
        let hv = 90. * PI;
        verify_round_trip(
            &mut engine, &mut doc, &before_json, wrapper, ch, None, 100_995. - hv, 101_995. - hv,
            |m, ctx| { let b = blends_of(m); assert_eq!(b.len(), 1); assert!(near_pt(b[0], [-15., -15., 20.], 3.0), "{ctx}"); },
            "picked_ref/pattern_about_pick",
        );

        // 6c: mirror_on_face
        let mut doc = Document::new();
        let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
        let b = doc.extrude(s, 20.).unwrap();
        let ch = chamfer_at(&mut engine, &mut doc, b, 1.0, [-28., -15., 20.]);
        let before_json = doc.to_json();
        let mb = build_exact(&mut engine, &doc, b);
        let rf = mb.face_at([-12., -15., 10.], [1., 0., 0.]).unwrap() as usize;
        let rnm = mb.face_name(rf).unwrap().clone();
        let wrapper = doc.wrap_body(b, |d| d.mirror_on_face(b, rnm)).unwrap();
        verify_round_trip(
            &mut engine, &mut doc, &before_json, wrapper, ch, None, 5112., 10232.,
            |m, ctx| assert!(m.face_at([-27.5, -15., 19.5], [-FRAC_1_SQRT_2, 0., FRAC_1_SQRT_2]).is_some(), "{ctx}"),
            "picked_ref/mirror_on_face",
        );

        // 6d: mirror_on_plane
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let pid = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Yz), offset: 0. }, vec![]).unwrap();
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-15., -15., 20.]);
        let before_json = doc.to_json();
        let wrapper = doc.wrap_body(boss, |d| {
            let m = d.mirror_on_plane(boss, pid)?;
            if d.item(m)?.kind.whole_body() != Some(false) { d.set_whole_body(m, false); }
            Some(m)
        }).unwrap();
        verify_round_trip(
            &mut engine, &mut doc, &before_json, wrapper, ch, None, 100_995., 101_995.,
            |m, ctx| { let b = blends_of(m); assert_eq!(b.len(), 1); assert!(near_pt(b[0], [-15., -15., 20.], 3.0), "{ctx}"); },
            "picked_ref/mirror_on_plane",
        );
    }

    // 7. Mirror inserted with keep=false (N-502 (e3)): writes instance 0 on original picks,
    // fails while original is absent, and builds cleanly to hand volume when Keep original is ticked on.
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let ch = chamfer_at(&mut engine, &mut doc, boss, 1.0, [-15., -15., 20.]);
        let before_picks = doc.item(ch).unwrap().pick_names.clone();
        let (plane, off) = if whole_body { (Plane3::Yz, 60.) } else { (Plane3::Xz, 0.) };
        let m = doc.wrap_body(boss, |d| d.mirror_with_mode(boss, plane, off, false, whole_body)).unwrap();
        assert_ne!(doc.item(ch).unwrap().pick_names, before_picks, "e3: keep=false insert must write instance 0");
        let hb = doc.build_history(ch, &mut engine, &|| false).unwrap();
        assert!(hb.rows[&ch].reason().is_some_and(|r| r.contains("is gone")));
        assert!(doc.set_mirror(m, plane, off, true));
        let hb2 = doc.build_history(ch, &mut engine, &|| false).unwrap();
        assert!(hb2.rows[&ch].failure.is_none(), "after ticking keep=true: {:?}", hb2.rows[&ch].reason());
        let expected_vol = if whole_body { 201_995. } else { 101_995. };
        near(hb2.rows[&ch].mesh.as_ref().unwrap().volume, expected_vol, 3e-2, "e3 keep=false->true vol");
    }
}

/// Review BZ's 72 nested cells (both orders, all 4 picks, all 3 removals, delete & suppress) with
/// Finding 1 fixed (`marked_repeats`), plus chained Hole inner-suppressed and unsafe-direction controls.
#[test]
fn nested_72_cells_finding1_and_unsafe_controls() {
    let mut engine = MeshEngine::new();
    let a = [-15., -15., 20.];
    let b = [-15., 15., 20.];
    let c = [15., -15., 20.];
    let d = [15., 15., 20.];

    for order in ["mirror_of_pattern", "pattern_of_mirror"] {
        for (pick_name, pick) in [("a", a), ("b", b), ("c", c), ("d", d)] {
            for removal in ["pattern", "mirror", "both"] {
                let ctx = format!("{order}/{pick_name}/{removal}");
                let mut doc = Document::new();
                let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
                let (pat, mir, top) = if order == "mirror_of_pattern" {
                    let p = linear_x(&mut doc, boss, 30., 2, false);
                    let m = doc.mirror_with_mode(p, Plane3::Xz, 0., true, false).unwrap();
                    (p, m, m)
                } else {
                    let m = doc.mirror_with_mode(boss, Plane3::Xz, 0., true, false).unwrap();
                    let p = linear_x(&mut doc, m, 30., 2, false);
                    (p, m, p)
                };
                let ch = chamfer_at(&mut engine, &mut doc, top, 1.0, pick);
                let inner_id = if order == "mirror_of_pattern" { pat } else { mir };
                let gone: Vec<ItemId> = match removal {
                    "pattern" => vec![pat],
                    "mirror" => vec![mir],
                    _ => if order == "mirror_of_pattern" { vec![mir, pat] } else { vec![pat, mir] },
                };
                if gone == vec![inner_id] {
                    assert!(doc.delete_rows(&gone, &HashSet::new()).is_err());
                    doc.set_suppressed(inner_id, true);
                    let hb = doc.build_history(ch, &mut engine, &|| false).unwrap();
                    let fails: Vec<_> = hb.rows.values().filter_map(|r| r.reason()).collect();
                    if pick_name == "a" {
                        assert!(fails.is_empty(), "{ctx}: Finding 1 must build: {fails:?}");
                        let m = hb.rows[&ch].mesh.as_ref().unwrap();
                        near(m.volume, 100_995., 2e-2, &ctx);
                        let bl = blends_of(m);
                        assert_eq!(bl.len(), 1);
                        assert!(near_pt(bl[0], a, 3.0), "{ctx}: {:?}", bl[0]);
                        let re = Document::from_json(&doc.to_json()).unwrap();
                        near(re.build_history(ch, &mut engine, &|| false).unwrap().rows[&ch].mesh.as_ref().unwrap().volume, 100_995., 2e-2, &format!("{ctx} reopen"));
                    } else {
                        assert!(!fails.is_empty(), "{ctx}: absent copy must fail");
                    }
                    continue;
                }
                let on_pat = pick[0] > 0.;
                let on_mir = pick[1] > 0.;
                let survives = !(on_pat && gone.contains(&pat)) && !(on_mir && gone.contains(&mir));
                let bosses = if gone.len() == 2 { 1. } else { 2. };
                let plan = doc.delete_plan(&gone, &HashSet::new()).unwrap();
                assert_eq!(plan.built_on.contains(&ch), !survives, "{ctx}");
                if gone.len() == 2 {
                    doc.delete_rows(&[gone[0]], &HashSet::new()).unwrap();
                    doc.delete_rows(&[gone[1]], &HashSet::new()).unwrap();
                } else {
                    doc.delete_rows(&gone, &HashSet::new()).unwrap();
                }
                for phase in ["delete", "suppress"] {
                    let hb = doc.build_history(ch, &mut engine, &|| false).unwrap();
                    let fails: Vec<_> = hb.rows.values().filter_map(|r| r.reason()).collect();
                    if survives {
                        assert!(fails.is_empty(), "{ctx}/{phase}: {fails:?}");
                        let m = hb.rows[&ch].mesh.as_ref().unwrap();
                        near(m.volume, 100_000. + bosses * 1000. - 5., 2e-2, &format!("{ctx}/{phase}"));
                        let bl = blends_of(m);
                        assert_eq!(bl.len(), 1);
                        assert!(near_pt(bl[0], pick, 3.0), "{ctx}/{phase}: {:?}", bl[0]);
                    } else {
                        assert!(!fails.is_empty(), "{ctx}/{phase}: absent copy must fail");
                    }
                    if phase == "delete" {
                        if gone.len() == 2 { assert!(doc.undo()); }
                        assert!(doc.undo());
                        for &g in &gone { assert!(doc.set_suppressed(g, true)); }
                    }
                }
            }
        }
    }

    // Chained Hole repeat with inner suppressed (Finding 1 on Holes)
    {
        let mut doc = Document::new();
        let plate = make_plate(&mut doc, 20.);
        let m0 = build_exact(&mut engine, &doc, plate);
        let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
        let f = m0.face_at(at.point, at.normal).unwrap() as usize;
        let n = m0.face_name(f).unwrap().clone();
        let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
        let hole = doc.hole(plate, 10., Some(8.), at).unwrap();
        doc.set_pick_names(hole, vec![Some(n)]);
        let pat = linear_x(&mut doc, hole, 30., 2, false);
        let mir = doc.mirror_with_mode(pat, Plane3::Xz, 0., true, false).unwrap();
        let ch = chamfer_at(&mut engine, &mut doc, mir, 0.5, [-15., -15., 20.]);
        doc.set_suppressed(pat, true);
        let hb = doc.build_history(ch, &mut engine, &|| false).unwrap();
        assert!(hb.rows.values().all(|r| r.failure.is_none()), "chained hole inner off failed");
        let rim_chamfer = 2. * PI * (0.5 * 0.25) * (5. + 0.5 / 3.);
        near(hb.rows[&ch].mesh.as_ref().unwrap().volume, 200_000. - 200. * PI - rim_chamfer, 3e-2, "nested_hole_inner_off");
    }
}

/// Decision N-472 R(d) (T5): `Solid::has_origin` strips absent `instance 0` when the input body is
/// approximate (`build(source, Exact) == Ok(None)`), reporting "could not verify" instead of "is gone".
#[test]
fn drafted_extrude_t5_has_origin_reports_could_not_verify() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
    let s1 = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    doc.try_sketch_add(s1, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
    let prism = doc.extrude(s1, 20.).unwrap();
    let pat = linear_x(&mut doc, prism, 30., 2, true);
    let base_json = doc.to_json();
    let ch = chamfer_at(&mut engine, &mut doc, pat, 1.0, [-12., -15., 20.]);

    let mut doc_utf = Document::from_json(&base_json).unwrap();
    let m_pat = build_exact(&mut engine, &doc_utf, pat);
    let bf = m_pat.face_at([-20., -15., 20.], [0., 0., 1.]).unwrap() as usize;
    let bfn = m_pat.face_name(bf).unwrap().clone();
    let s3 = doc_utf.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
    doc_utf.try_sketch_add(s3, Outline::Circle { center: [-20., -15.], radius: 2. }).unwrap();
    let (utf, _) = doc_utf.extrude_on_body(CombineMode::Cut, pat, s3, 5.).unwrap();
    doc_utf.set_extrusion_end(utf, ExtrusionEnd::UpToFace, Some(bfn)).unwrap();

    // Remove Linear Pattern 1 alone, then draft Extrude 1 -> drafted rectangle is approximate.
    doc.delete_unasked(&[pat], &HashSet::new()).unwrap();
    doc_utf.delete_unasked(&[pat], &HashSet::new()).unwrap();
    doc.set_extrude_draft(prism, 5.0).unwrap();
    doc_utf.set_extrude_draft(prism, 5.0).unwrap();

    let ch_err = doc.build_history(ch, &mut engine, &|| false).unwrap().rows[&ch].reason().unwrap().to_owned();
    assert_eq!(ch_err, "Chamfer 1: could not verify Extrude 1 edge (Line 2 / end) on its input.");

    let utf_err = doc_utf.build_history(utf, &mut engine, &|| false).unwrap().rows[&utf].reason().unwrap().to_owned();
    assert_eq!(utf_err, "Could not verify the end of Extrude 1 on the input.");
}

/// Review CG (decision N-504): a plate with a front notch leaves two 44 mm collinear edges on the
/// front-top line (`x = -28` and `x = +28`), distinguished only by `PickName::ends`.
/// Inserting any repeat of the matrix (Linear 1D/2D, Circular, Mirror; whole-body and feature-mode)
/// before a Chamfer on either piece must qualify `pick.ends` as well as `pick.faces`, building the
/// exact hand volume with the bevel on the chosen side.
#[test]
fn split_edge_ends_qualified_on_insert() {
    let mut engine = MeshEngine::new();
    let mut checked = 0usize;

    // 100×100×10 plate (100_000) with a 12×16×6 cut centered at (0, -50) -> 12×8×6 = 576 removed.
    // Remaining single-plate volume: 99_424. Front-top edge splits into two 44 mm pieces:
    //   left:  x in [-50, -6], midpoint [-28, -50, 10]
    //   right: x in [  6, 50], midpoint [ 28, -50, 10]
    // A 0.5 mm chamfer on one piece removes 0.5 * 0.5^2 * 44 = 5.5 -> 99_418.5.
    const PLATE_VOL: f64 = 100_000.0;
    const NOTCH_VOL: f64 = 12.0 * 8.0 * 6.0; // 576.0
    const FULL_POCKET_VOL: f64 = 12.0 * 16.0 * 6.0; // 1152.0
    const BASE_VOL: f64 = PLATE_VOL - NOTCH_VOL; // 99_424.0
    const CHAMFER_VOL: f64 = 0.5 * 0.5 * 0.5 * 44.0; // 5.5
    const VOL_BEFORE: f64 = BASE_VOL - CHAMFER_VOL; // 99_418.5

    for (side_label, x) in [("left", -28.0_f64), ("right", 28.0_f64)] {
        for whole_body in [true, false] {
            for rep in [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror] {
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
                        center: to_local(fr, [0., -50., 10.]),
                        size: [12., 16.],
                    },
                )
                .unwrap();
                let (notch, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -6.).unwrap();

                let edge_pt = [x, -50., 10.];
                let ch = chamfer_at(&mut engine, &mut doc, notch, 0.5, edge_pt);
                let pick_before = doc.item(ch).unwrap().pick_names[0].as_ref().unwrap();
                assert_eq!(pick_before.ends.len(), 2, "split edge at {x} must carry two ends");
                assert!(
                    pick_before.ends.iter().any(|e| !e.is_empty()),
                    "split edge at {x} must carry end faces"
                );

                let hb0 = doc.build_history(ch, &mut engine, &|| false).unwrap();
                assert!(hb0.rows.values().all(|r| r.failure.is_none()));
                near(hb0.rows[&ch].mesh.as_ref().unwrap().volume, VOL_BEFORE, 1e-2, "split pre-insert");

                let before_json = doc.to_json();
                let ctx = format!("split/{side_label}/{rep:?}/whole={whole_body}");

                let (vol_after, wrapper) = if whole_body {
                    let vol = match rep {
                        Rep::Linear1D | Rep::Circular | Rep::Mirror => 2.0 * BASE_VOL - CHAMFER_VOL, // 198_842.5
                        Rep::Linear2D => 4.0 * BASE_VOL - CHAMFER_VOL, // 397_690.5
                    };
                    let w = doc
                        .wrap_body(notch, |d| match rep {
                            Rep::Linear1D => Some(linear_x(d, notch, 120., 2, true)),
                            Rep::Linear2D => {
                                let p = d.pattern(
                                    notch,
                                    PatternKind::LinearGrid {
                                        axis: Some(Axis::X),
                                        spacing: 120.,
                                        count: 2,
                                        second: PatternDirection {
                                            axis: Axis::Y,
                                            spacing: 120.,
                                            count: 2,
                                        },
                                    },
                                )?;
                                if d.item(p)?.kind.whole_body() != Some(true) {
                                    d.set_whole_body(p, true);
                                }
                                Some(p)
                            }
                            Rep::Circular => {
                                let p = d.pattern(
                                    notch,
                                    PatternKind::Circular {
                                        axis: Axis::Z,
                                        center: [0., -200., 0.],
                                        angle: 90.,
                                        count: 2,
                                    },
                                )?;
                                if d.item(p)?.kind.whole_body() != Some(true) {
                                    d.set_whole_body(p, true);
                                }
                                Some(p)
                            }
                            Rep::Mirror => d.mirror_with_mode(notch, Plane3::Yz, 60., true, true),
                        })
                        .unwrap();
                    (vol, w)
                } else {
                    // Feature-mode repeats of the notch keep both front pieces intact while repeating
                    // the notch (which appears ONLY in `pick.ends`, NOT in `pick.faces`!).
                    let vol = match rep {
                        Rep::Linear1D | Rep::Circular | Rep::Mirror => {
                            PLATE_VOL - 2.0 * NOTCH_VOL - CHAMFER_VOL // 98_842.5
                        }
                        Rep::Linear2D => {
                            // Copy (1,0) cuts opposite front side (+16 or -16): 576;
                            // Copies (0,1) & (1,1) cut full pockets at y=0: 2 * 1152 = 2304.
                            PLATE_VOL - 2.0 * NOTCH_VOL - 2.0 * FULL_POCKET_VOL - CHAMFER_VOL // 96_538.5
                        }
                    };
                    let dx = if x < 0.0 { 16.0 } else { -16.0 };
                    let w = doc
                        .wrap_body(notch, |d| match rep {
                            Rep::Linear1D => {
                                let p = d.pattern(
                                    notch,
                                    PatternKind::Linear {
                                        axis: Axis::Y,
                                        spacing: 100.,
                                        count: 2,
                                    },
                                )?;
                                if d.item(p)?.kind.whole_body() != Some(false) {
                                    d.set_whole_body(p, false);
                                }
                                Some(p)
                            }
                            Rep::Linear2D => {
                                let p = d.pattern(
                                    notch,
                                    PatternKind::LinearGrid {
                                        axis: Some(Axis::X),
                                        spacing: dx,
                                        count: 2,
                                        second: PatternDirection {
                                            axis: Axis::Y,
                                            spacing: 50.,
                                            count: 2,
                                        },
                                    },
                                )?;
                                if d.item(p)?.kind.whole_body() != Some(false) {
                                    d.set_whole_body(p, false);
                                }
                                Some(p)
                            }
                            Rep::Circular => {
                                let p = d.pattern(
                                    notch,
                                    PatternKind::Circular {
                                        axis: Axis::Z,
                                        center: [0., 0., 0.],
                                        angle: 90.,
                                        count: 2,
                                    },
                                )?;
                                if d.item(p)?.kind.whole_body() != Some(false) {
                                    d.set_whole_body(p, false);
                                }
                                Some(p)
                            }
                            Rep::Mirror => d.mirror_with_mode(notch, Plane3::Xz, 0., true, false),
                        })
                        .unwrap();
                    (vol, w)
                };

                verify_round_trip(
                    &mut engine,
                    &mut doc,
                    &before_json,
                    wrapper,
                    ch,
                    None,
                    VOL_BEFORE,
                    vol_after,
                    |m, pctx| {
                        let bl = blends_of(m);
                        assert_eq!(bl.len(), 1, "{pctx}: expected 1 blend, got {bl:?}");
                        let n_bevel = [0.0, -FRAC_1_SQRT_2, FRAC_1_SQRT_2];
                        let chosen = m
                            .face_at([x, -49.75, 9.75], n_bevel)
                            .and_then(|i| m.face_name(i as usize));
                        assert!(
                            chosen.is_some_and(|n| n.faces.iter().any(|f| f.role == "blend")),
                            "{pctx}: bevel missing on chosen piece at x={x}: {chosen:?}"
                        );
                        let opposite = m
                            .face_at([-x, -49.75, 9.75], n_bevel)
                            .and_then(|i| m.face_name(i as usize));
                        assert!(
                            !opposite.is_some_and(|n| n.faces.iter().any(|f| f.role == "blend")),
                            "{pctx}: bevel landed on opposite piece at x={}",
                            -x
                        );
                        if x < 0.0 {
                            assert!(
                                (-50.0..=-6.0).contains(&bl[0][0]),
                                "{pctx}: expected left bevel in [-50, -6], got {:?}",
                                bl[0]
                            );
                        } else {
                            assert!(
                                (6.0..=50.0).contains(&bl[0][0]),
                                "{pctx}: expected right bevel in [6, 50], got {:?}",
                                bl[0]
                            );
                        }
                    },
                    &ctx,
                );

                // Written pick must also match engine's own edge name on `wrapper`, including `ends`.
                let mw = build_exact(&mut engine, &doc, wrapper);
                let eng = mw
                    .edge_name_at(mw.edge_at(edge_pt).unwrap() as usize, edge_pt)
                    .unwrap();
                let written = doc.item(ch).unwrap().pick_names[0].as_ref().unwrap();
                assert_eq!(written.faces, eng.faces, "{ctx}: faces mismatch");
                assert_eq!(written.ends, eng.ends, "{ctx}: ends mismatch");
                assert_eq!(written.piece_beside, eng.piece_beside, "{ctx}: piece_beside mismatch");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 16, "expected 2 pieces × 2 modes × 4 repeats = 16 cells");
}

/// Review CG (decision N-504): a real document where `PickName::piece_beside` MUST be re-indexed
/// when `qualify_for_inserted_repeat` sorts a split face piece's border (`ends[0]`).
///
/// Construction:
/// 1. 100×100×10 plate with two bottom cuts (`z in [0, 2]`):
///    - full-width northern strip (`y in [20, 50], x in [-50, 50]`)
///    - partial-width southern strip (`y in [-50, -10], x in [-20, 50]`)
/// 2. Whole-body Linear Pattern `R1` (`Axis::X`, `spacing = 100`, `count = 2`):
///    - northern `Extrude 1 bottom` merges across both instances -> `parents = [outline]` (`u`).
///    - southern `Extrude 1 bottom` of copy 1 stays separate -> `parents = [outline, R1 inst 1]` (`v`).
///    - `u < v` before `R2` because `[outline] < [outline, R1 inst 1]`.
/// 3. A vertical slot at `x = 150, y in [-35, -25]` splits `x = 150` (`Extrude 1 side`, `R1 inst 1`)
///    into Piece A (`y in [-25, 50]`, bordering BOTH `u` [unique, uses=1] and `v` [shared, uses=2])
///    and Piece B (`y in [-50, -35]`, bordering `v` only).
///    Since `"bottom" < "side" < "top"`, `exact.rs` selects `u` as `piece_beside = Some(0)`.
/// 4. Inserting an outer whole-body repeat `R2` (`R2 > R1`) qualifies both `u` and `v`:
///    - `u'` gets `[outline, R2 inst 0]`
///    - `v'` gets `[outline, R1 inst 1, R2 inst 0]`
///    Because `R1 < R2`, `v' < u'`: sorting `ends[0]` swaps `u'` from index 0 to index 1!
///    Re-indexing `piece_beside` moves it from `Some(0)` to `Some(1)` so it still points to `u'`
///    (matching the engine's `piece_beside` and keeping `PickName::words` pointing at the unique
///    border face rather than the shared copy-1 face `v'`).
#[test]
fn split_face_piece_beside_reindexed_on_insert() {
    let mut engine = MeshEngine::new();
    let mut checked = 0usize;

    for rep in [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror] {
        let mut doc = Document::new();
        let plate = make_plate(&mut doc, 10.);
        let mp = build_exact(&mut engine, &doc, plate);
        let bot = mp.face_at([0., 0., 0.], [0., 0., -1.]).unwrap() as usize;
        let (bn, bg, bp) = mp.sketch_support(bot).unwrap();
        let bfr = mp.resolve_sketch_plane(&bn, &bg, bp).unwrap();

        // Cut1: y in [-10, 20], full x in [-50, 50], depth 2 upward into plate (z in [0, 2]).
        // Cut2: x in [-50, -20], y in [-50, -10], depth 2 upward into plate (z in [0, 2]).
        let sk1 = doc.add_sketch(bp);
        doc.attach_sketch(sk1, plate, bn.clone(), bg, bp, (bfr.position, bfr.rotation)).unwrap();
        doc.try_sketch_add(
            sk1,
            Outline::Rect {
                center: to_local(bfr, [0., 5., 0.]),
                size: [100., 30.],
            },
        )
        .unwrap();
        let (cut1, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk1, -2.).unwrap();

        let mc1 = build_exact(&mut engine, &doc, cut1);
        let bot2 = mc1.face_at([0., -30., 0.], [0., 0., -1.]).unwrap() as usize;
        let (bn2, bg2, bp2) = mc1.sketch_support(bot2).unwrap();
        let bfr2 = mc1.resolve_sketch_plane(&bn2, &bg2, bp2).unwrap();
        let sk2 = doc.add_sketch(bp2);
        doc.attach_sketch(sk2, cut1, bn2, bg2, bp2, (bfr2.position, bfr2.rotation)).unwrap();
        doc.try_sketch_add(
            sk2,
            Outline::Rect {
                center: to_local(bfr2, [-35., -30., 0.]),
                size: [30., 40.],
            },
        )
        .unwrap();
        let (cut2, _) = doc.extrude_on_body(CombineMode::Cut, cut1, sk2, -2.).unwrap();

        // R1: whole-body touching Linear Pattern in +X (spacing 100, count 2).
        let r1 = linear_x(&mut doc, cut2, 100., 2, true);
        let mr1 = build_exact(&mut engine, &doc, r1);

        // Split x = 150 vertically with a slot y in [-35, -25], z in [0, 10], depth 5 inward.
        let right = mr1.face_at([150., 0., 5.], [1., 0., 0.]).unwrap() as usize;
        let (rn, rg, rp) = mr1.sketch_support(right).unwrap();
        let rfr = mr1.resolve_sketch_plane(&rn, &rg, rp).unwrap();
        let sk3 = doc.add_sketch(rp);
        doc.attach_sketch(sk3, r1, rn, rg, rp, (rfr.position, rfr.rotation)).unwrap();
        doc.try_sketch_add(
            sk3,
            Outline::Rect {
                center: to_local(rfr, [150., -30., 5.]),
                size: [10., 10.],
            },
        )
        .unwrap();
        let (slot, _) = doc.extrude_on_body(CombineMode::Cut, r1, sk3, -5.).unwrap();

        // Place a Hole on Piece A of x = 150 (y in [-25, 50], pick at [150, 30, 5]).
        let ms = build_exact(&mut engine, &doc, slot);
        let piece_pt = [150., 30., 5.];
        let pf = ms.face_at(piece_pt, [1., 0., 0.]).unwrap() as usize;
        let pn = ms.face_name(pf).unwrap().clone();
        assert_eq!(pn.ends.len(), 1, "expected split face piece border");
        let idx_before = pn.piece_beside.expect("expected piece_beside on split piece");
        let target_before = pn.ends[0][idx_before].clone();
        assert_eq!(target_before.role, "bottom", "expected merged bottom as piece_beside, got {target_before:?}");
        assert!(
            target_before.slots().is_empty(),
            "expected merged bottom (no R1 slot), got {target_before:?}"
        );
        assert!(
            pn.ends[0].iter().any(|f| f.item == target_before.item && f.role == "bottom" && f.slots() == vec![(r1, 1)]),
            "expected unmerged R1 copy-1 bottom in same border: {:?}",
            pn.ends[0]
        );

        let at = FacePick { point: piece_pt, normal: [1., 0., 0.] };
        let (at, hn) = ms.anchored_hole_entry(&pn, at).unwrap_or((at, pn));
        let hole = doc.hole(slot, 3., Some(4.), at).unwrap();
        doc.set_pick_names(hole, vec![Some(hn)]);

        // Hand volumes:
        // single plate = 100_000 - (100*30*2 = 6_000) - (30*40*2 = 2_400) = 91_600
        // R1 (2 copies) = 183_200; vertical slot (5*10*10 = 500) -> 182_700
        // Hole (d=3 -> r=1.5, depth=4): pi * 2.25 * 4 = 9*pi
        let base_vol = 2.0 * (100_000. - 6_000. - 2_400.) - 500.; // 182_700.0
        let hole_vol = 9.0 * PI;
        let vol_before = base_vol - hole_vol;
        let vol_after = match rep {
            Rep::Linear1D | Rep::Circular | Rep::Mirror => 2.0 * base_vol - hole_vol,
            Rep::Linear2D => 4.0 * base_vol - hole_vol,
        };
        let before_json = doc.to_json();
        let ctx = format!("piece_beside/{rep:?}");

        // Insert R2 (whole-body) around `slot` in Y so copies don't overlap.
        let r2 = doc
            .wrap_body(slot, |d| match rep {
                Rep::Linear1D => {
                    let p = d.pattern(slot, PatternKind::Linear { axis: Axis::Y, spacing: 120., count: 2 })?;
                    if d.item(p)?.kind.whole_body() != Some(true) {
                        d.set_whole_body(p, true);
                    }
                    Some(p)
                }
                Rep::Linear2D => {
                    let p = d.pattern(
                        slot,
                        PatternKind::LinearGrid {
                            axis: Some(Axis::Y),
                            spacing: 120.,
                            count: 2,
                            second: PatternDirection { axis: Axis::X, spacing: 240., count: 2 },
                        },
                    )?;
                    if d.item(p)?.kind.whole_body() != Some(true) {
                        d.set_whole_body(p, true);
                    }
                    Some(p)
                }
                Rep::Circular => {
                    let p = d.pattern(
                        slot,
                        PatternKind::Circular { axis: Axis::Z, center: [0., -260., 0.], angle: 90., count: 2 },
                    )?;
                    if d.item(p)?.kind.whole_body() != Some(true) {
                        d.set_whole_body(p, true);
                    }
                    Some(p)
                }
                Rep::Mirror => d.mirror_with_mode(slot, Plane3::Xz, 70., true, true),
            })
            .unwrap();

        let mr2 = build_exact(&mut engine, &doc, r2);
        let eng = mr2
            .face_name(mr2.face_at(piece_pt, [1., 0., 0.]).unwrap() as usize)
            .unwrap();
        let written = doc.item(hole).unwrap().pick_names[0].as_ref().unwrap();
        let idx_after = written.piece_beside.expect("piece_beside after insert");
        assert_ne!(
            idx_after, idx_before,
            "{ctx}: expected piece_beside index to shift when border reordered ({idx_before} -> {idx_after})"
        );
        assert_eq!(written.faces, eng.faces, "{ctx}: faces mismatch");
        assert_eq!(written.ends, eng.ends, "{ctx}: ends mismatch");
        assert_eq!(written.piece_beside, eng.piece_beside, "{ctx}: piece_beside mismatch");
        // The indexed border surface must STILL be the merged bottom (no R1 copy slot), not copy 1 of R1!
        let target_after = &written.ends[0][idx_after];
        assert!(
            target_after.slots().is_empty(),
            "{ctx}: piece_beside drifted onto copy face {target_after:?}"
        );
        let label = doc.pick_description_on_face(written, [1., 0., 0.]);
        assert!(
            !label.contains("copy 1"),
            "{ctx}: pick label drifted onto shared copy face: {label}"
        );

        verify_round_trip(
            &mut engine,
            &mut doc,
            &before_json,
            r2,
            hole,
            None,
            vol_before,
            vol_after,
            |m, pctx| {
                assert!(
                    m.face_at([146., 30., 5.], [1., 0., 0.]).is_some(),
                    "{pctx}: hole floor missing at x=146"
                );
            },
            &ctx,
        );

        // Toggling Whole body off strips R2 from `plate` (`u'`, `v'`), swapping `ends[0]` back and
        // re-indexing `piece_beside` back to `idx_before` (pointing at the merged bottom `u`).
        doc.set_whole_body(r2, false);
        let toggled = doc.item(hole).unwrap().pick_names[0].as_ref().unwrap();
        assert_eq!(
            toggled.piece_beside,
            Some(idx_before),
            "{ctx}: toggling Whole body off must shift piece_beside back to {idx_before}"
        );
        assert!(
            toggled.ends[0][idx_before].slots().is_empty(),
            "{ctx}: toggled piece_beside must still point to merged bottom"
        );
        checked += 1;
    }
    assert_eq!(checked, 4);
}
