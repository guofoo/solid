//! Law V (a), (c), (f), (g), (h) (decisions N-459, N-485, N-496, N-524, N-533, N-534):
//! - (f) Late pre-omission nested answers carrying `sketch_error` do not mark a
//!   history-covered sketch failed in any delivery order.
//! - (a), (c), (h) What a sketch or reference plane waits for is answered in one
//!   place (`Document::failed_support_in`) from the installed histories, so a free
//!   sketch reads what a used sketch reads: same row, failure sentence, advice, and
//!   Edit Sketch bar, never waiting on an omitted feature.
//! - (g) `restored_support` re-asks a free projected-edge sketch once when its
//!   followed stock's history arrives with a left-out set, and not again on reply.
//! - (i) While a support's history is pending, a free row reads as checking.
//!   Selection cannot change the cause's reason (N-575).
use super::*;
use solid_engine::{
    Constraint, Engine, FacePick, MeshEngine, Outline, PickName, Plane, Plane3, ProjectedCurve,
    Segment,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, PatternKind, PlaneFace, PlaneSupport,
    ReferencePlane, Shape, ShapeKind,
};
use std::collections::{BTreeMap, HashSet};

fn add_box(doc: &mut Document, size: [f64; 3], pos: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    doc.set_position(id, pos);
    id
}

fn add_unrelated_failing(doc: &mut Document) -> ItemId {
    let b = add_box(doc, [5., 5., 5.], [250., 80., 0.]);
    doc.fillet(b, 200., vec![]).unwrap()
}

fn pick_face(doc: &Document, engine: &mut MeshEngine, body: ItemId, at: [f64; 3], normal: [f64; 3]) -> (PlaneFace, PickName) {
    let mesh = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let fi = mesh.face_at(at, normal).expect("face_at");
    let (name, grid, plane) = mesh.sketch_support(fi as usize).expect("sketch_support");
    (PlaneFace { target: body, grid, plane }, name)
}

fn project_edge_into(doc: &mut Document, engine: &mut MeshEngine, sketch: ItemId, stock: ItemId) -> solid_engine::CurveId {
    let query = doc.sketch_projection_query(sketch, &[stock], &HashSet::new(), &HashSet::new()).expect("projection query");
    let mesh = engine.build(&query).expect("build projection query");
    let edge = mesh.sketch_edges.iter()
        .find(|e| e.unique && e.source == Some(stock) && matches!(e.curve, Some(ProjectedCurve::Line { .. })))
        .or_else(|| mesh.sketch_edges.iter().find(|e| e.unique && e.source == Some(stock) && e.curve.is_some()))
        .expect("no unique projectable edge on stock");
    doc.convert_edges(sketch, std::slice::from_ref(edge), true).expect("convert_edges")[0]
}

fn project_line_x(doc: &mut Document, engine: &mut MeshEngine, sketch: ItemId, stock: ItemId, x: f64) -> solid_engine::CurveId {
    let query = doc.sketch_projection_query(sketch, &[stock], &HashSet::new(), &HashSet::new()).expect("projection query");
    let mesh = engine.build(&query).expect("build projection query");
    let edge = mesh.sketch_edges.iter()
        .find(|e| e.unique && e.source == Some(stock) && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[0] - x).abs() < 1e-3 && (b[0] - x).abs() < 1e-3))
        .unwrap_or_else(|| panic!("no line x={x} on {stock}"));
    doc.convert_edges(sketch, std::slice::from_ref(edge), true).expect("convert_edges")[0]
}

fn box_with_edge_fillet(doc: &mut Document, size: [f64; 3], pos: [f64; 3], radius: f64) -> (ItemId, ItemId) {
    let b = add_box(doc, size, pos);
    let edge = [size[0] * 0.5, size[1] * 0.5, 0.];
    let f = doc.fillet(b, radius, vec![edge]).unwrap();
    (b, f)
}

fn projected_extrude_body(doc: &mut Document, engine: &mut MeshEngine, src: ItemId, z: f64, rect_center: [f64; 2]) -> (ItemId, ItemId) {
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0., 0., 0.]).unwrap();
    let _c = project_edge_into(doc, engine, sk, src);
    doc.sketch_add(sk, Outline::Rect { center: rect_center, size: [14., 10.] }).unwrap();
    let ext = doc.extrude(sk, 8.).unwrap();
    (sk, ext)
}

fn add_follower(doc: &mut Document, engine: &mut MeshEngine, stock: ItemId, z: f64, used: bool) -> (ItemId, Option<ItemId>) {
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0., 0., 0.]).unwrap();
    let _c = project_edge_into(doc, engine, sk, stock);
    doc.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [8., 8.] }).unwrap();
    let ext = if used { Some(doc.extrude(sk, 3.).unwrap()) } else { None };
    (sk, ext)
}

fn add_follower_x20(doc: &mut Document, engine: &mut MeshEngine, stock: ItemId, used: bool) -> (ItemId, Option<ItemId>) {
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 30.], [0., 0., 0.]).unwrap();
    let c_ref = project_line_x(doc, engine, sk, stock, 20.);
    doc.sketch_add(sk, Outline::Rect { center: [15., 0.], size: [10., 10.] }).unwrap();
    let g0 = doc.sketch_geometry(sk).unwrap();
    let sk_ref = features::sketch(doc, sk).unwrap();
    let p_br = g0.points.iter().find(|(pid, p)| !sk_ref.is_part_point(*pid) && (p[0] - 20.).abs() < 1e-3 && (p[1] + 5.).abs() < 1e-3).unwrap().0;
    let rect_curves: Vec<u32> = g0.curves.iter().filter(|(cid, _)| !sk_ref.is_part_curve(*cid) && sk_ref.datum_axis(*cid).is_none()).map(|(cid, _)| *cid).collect();
    doc.sketch_constrain(sk, Constraint::PointOn(p_br, c_ref)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[0], 10.)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[1], 10.)).unwrap();
    let ext = if used { Some(doc.extrude(sk, 3.).unwrap()) } else { None };
    (sk, ext)
}

fn roundtrip(doc: Document) -> Document {
    Document::from_json(&doc.to_json()).expect("roundtrip")
}

fn walkup_doc(width: f64, used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let (sk, ext) = add_follower_x20(&mut doc, &mut engine, b, used);
    if (width - 40.).abs() > 1e-9 {
        doc.set_shape(b, Shape::Box { width, height: 20., depth: 30. });
    }
    doc.fillet(b, 200., vec![]).unwrap();
    (roundtrip(doc), sk, ext)
}

fn transitive_doc(used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, b, 25., [0., 0.]);
    let (sk, ext) = add_follower(&mut doc, &mut engine, up_ext, 50., used);
    doc.fillet(b, 200., vec![]).unwrap();
    (roundtrip(doc), sk, ext)
}

fn deliver_kind(app: &mut App, cx: &mut Cx, kind: Mail) {
    wait(app, kind);
    app.s.gate_release(kind);
    app.handle_event(cx, &Event::Signal);
    app.s.gate_hold_all();
}

fn finish_pending_nested(app: &mut App, cx: &mut Cx) {
    while !app.s.nested_builds.pending.is_empty() {
        deliver_kind(app, cx, Mail::Nested);
    }
}

#[derive(Clone, Copy, Debug)]
enum DeliveryOrder {
    NestedRawThenDisplayThenHistory,
    DisplayThenNestedRawThenHistory,
    DisplayThenHistoryThenNestedRaw,
    DisplayThenHist1ThenNestedRawThenHist2,
    DisplayThenHistoryThenNestedRawThenNestedOmit,
    DisplayThenNestedRawThenHistoryThenNestedOmit,
}

const ORDERS: &[DeliveryOrder] = &[
    DeliveryOrder::NestedRawThenDisplayThenHistory,
    DeliveryOrder::DisplayThenNestedRawThenHistory,
    DeliveryOrder::DisplayThenHistoryThenNestedRaw,
    DeliveryOrder::DisplayThenHist1ThenNestedRawThenHist2,
    DeliveryOrder::DisplayThenHistoryThenNestedRawThenNestedOmit,
    DeliveryOrder::DisplayThenNestedRawThenHistoryThenNestedOmit,
];

fn run_order(doc: &Document, order: DeliveryOrder) -> (App, Cx) {
    let (mut cx, mut app) = reentry::start(doc.build_snapshot());
    match order {
        DeliveryOrder::NestedRawThenDisplayThenHistory => {
            deliver_kind(&mut app, &mut cx, Mail::Nested);
            deliver_kind(&mut app, &mut cx, Mail::Display);
            deliver_kind(&mut app, &mut cx, Mail::History);
            finish_pending_nested(&mut app, &mut cx);
        }
        DeliveryOrder::DisplayThenNestedRawThenHistory => {
            deliver_kind(&mut app, &mut cx, Mail::Display);
            deliver_kind(&mut app, &mut cx, Mail::Nested);
            deliver_kind(&mut app, &mut cx, Mail::History);
            finish_pending_nested(&mut app, &mut cx);
        }
        DeliveryOrder::DisplayThenHistoryThenNestedRaw => {
            deliver_kind(&mut app, &mut cx, Mail::Display);
            wait(&mut app, Mail::Nested);
            deliver_kind(&mut app, &mut cx, Mail::History);
            finish_pending_nested(&mut app, &mut cx);
            app.s.gate_release(Mail::Nested);
            app.handle_event(&mut cx, &Event::Signal);
            app.s.gate_hold_all();
        }
        DeliveryOrder::DisplayThenHist1ThenNestedRawThenHist2 => {
            deliver_kind(&mut app, &mut cx, Mail::Display);
            wait(&mut app, Mail::Nested);
            wait(&mut app, Mail::History);
            app.s.gate_release_some(Mail::History, 1);
            app.handle_event(&mut cx, &Event::Signal);
            app.s.gate_hold_all();
            app.s.gate_release(Mail::Nested);
            app.handle_event(&mut cx, &Event::Signal);
            app.s.gate_hold_all();
            app.s.gate_release(Mail::History);
            app.handle_event(&mut cx, &Event::Signal);
            app.s.gate_hold_all();
            finish_pending_nested(&mut app, &mut cx);
        }
        DeliveryOrder::DisplayThenHistoryThenNestedRawThenNestedOmit => {
            deliver_kind(&mut app, &mut cx, Mail::Display);
            wait(&mut app, Mail::Nested);
            deliver_kind(&mut app, &mut cx, Mail::History);
            finish_pending_nested(&mut app, &mut cx);
            app.s.gate_release(Mail::Nested);
            app.handle_event(&mut cx, &Event::Signal);
            app.s.gate_hold_all();
            app.refresh_document(&mut cx, true);
            finish_pending_nested(&mut app, &mut cx);
        }
        DeliveryOrder::DisplayThenNestedRawThenHistoryThenNestedOmit => {
            deliver_kind(&mut app, &mut cx, Mail::Display);
            deliver_kind(&mut app, &mut cx, Mail::Nested);
            deliver_kind(&mut app, &mut cx, Mail::History);
            finish_pending_nested(&mut app, &mut cx);
            app.refresh_document(&mut cx, true);
            finish_pending_nested(&mut app, &mut cx);
        }
    }
    app.handle_event(&mut cx, &Event::Signal);
    (app, cx)
}

#[test]
fn law_v_orders_used_and_free_clean_at_rest() {
    let cases: Vec<(&str, bool, f64, Document, ItemId, Option<ItemId>)> = vec![
        { let (d, sk, ext) = walkup_doc(60., true); ("WalkUp", true, 300., d, sk, ext) },
        { let (d, sk, ext) = walkup_doc(60., false); ("WalkUp", false, 0., d, sk, ext) },
        { let (d, sk, ext) = transitive_doc(true); ("Transitive", true, 192., d, sk, ext) },
        { let (d, sk, ext) = transitive_doc(false); ("Transitive", false, 0., d, sk, ext) },
    ];
    let mut cells = 0usize;
    for (name, used, hand_vol, doc, sk, ext) in &cases {
        for &order in ORDERS {
            if matches!(order, DeliveryOrder::DisplayThenHist1ThenNestedRawThenHist2)
                && *name == "WalkUp" && !*used
            {
                continue;
            }
            cells += 1;
            let (mut app, mut cx) = run_order(doc, order);
            assert!(
                app.s.build_failure(*sk).is_none(),
                "{name} used={used} {order:?}: false failure at rest: {:?}",
                app.s.build_failure(*sk)
            );
            let row_name = app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == *sk).unwrap().name;
            assert!(
                !row_name.contains("(failed)") && !row_name.contains("(waiting"),
                "{name} used={used} {order:?}: bad tree row {row_name}"
            );
            row(&mut app, &mut cx, *sk, 1);
            let bar = app.status_text();
            assert!(!bar.contains("is gone"), "{name} used={used} {order:?}: bar said 'is gone': {bar}");
            if let Some(ext_id) = ext {
                let vol = app.s.bodies.get(ext_id).map(|b| b.mesh.volume);
                assert!(
                    vol.is_some_and(|v| (v - *hand_vol).abs() < 1e-3),
                    "{name} used={used} {order:?}: extrude vol {vol:?} != {hand_vol}"
                );
            }
        }
    }
    assert_eq!(cells, 23);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Route {
    // Original 19 model routes (on and off)
    ModifierSource,
    CombineBase,
    CombineTool,
    CombineUpToFace,
    PatternWholeSource,
    PatternFeatureSeed,
    MirrorSource,
    MirrorOnPlane,
    SketchOnFace,
    FollowedEdgeUpstream,
    FollowedEdgeWalkUp,
    PlaneFromFaceStock,
    PlaneFromFaceFrame,
    PlaneMidwaySecondFace,
    RevolveSketchInput,
    SweepPathInput,
    LoftSectionInput,
    RibSketchInput,
    HoleSketchInput,
    // Transitive and non-passing walk-ups
    TransitiveWalkUp,
    NonPassingIntersectWalkUp,
    NonPassingIntersectWithFilletWalkUp,
    // Walk-ups through Chamfer, Shell, Hole, and empty Cut
    WalkUpChamfer200,
    WalkUpShell50,
    WalkUpHoleOff,
    WalkUpCutBlindEmpty,
    // Edge truly gone under failing passable (Findings 1a, 1b) and non-passing features
    GoneCutRemovesEdgeFillet200,
    GoneFillet1Chamfer200,
    GoneCutRemovesEdgeIntersectDisjoint,
    // Passable below non-passing (Finding 2) and above non-passing
    PassBelowNonPassFillet200Intersect,
    PassAboveNonPassIntersectFillet200,
    // Mirror without original, Pattern, Rib, and repeat failing on walk-up
    WalkUpMirrorNoKeepFails,
    WalkUpPatternFails,
    WalkUpRibFails,
    WalkUpRepeatFails,
    // Rolled-back walk-ups (rollwalk1, N-533/N-534)
    RolledBackWalkUpFillet200,
    RolledBackWalkUpIntersect,
    RolledBackWalkUpCutRemovesEdgeIntersect,
}

const ROUTES: &[Route] = &[
    Route::ModifierSource,
    Route::CombineBase,
    Route::CombineTool,
    Route::CombineUpToFace,
    Route::PatternWholeSource,
    Route::PatternFeatureSeed,
    Route::MirrorSource,
    Route::MirrorOnPlane,
    Route::SketchOnFace,
    Route::FollowedEdgeUpstream,
    Route::FollowedEdgeWalkUp,
    Route::PlaneFromFaceStock,
    Route::PlaneFromFaceFrame,
    Route::PlaneMidwaySecondFace,
    Route::RevolveSketchInput,
    Route::SweepPathInput,
    Route::LoftSectionInput,
    Route::RibSketchInput,
    Route::HoleSketchInput,
    Route::TransitiveWalkUp,
    Route::NonPassingIntersectWalkUp,
    Route::NonPassingIntersectWithFilletWalkUp,
    Route::WalkUpChamfer200,
    Route::WalkUpShell50,
    Route::WalkUpHoleOff,
    Route::WalkUpCutBlindEmpty,
    Route::GoneCutRemovesEdgeFillet200,
    Route::GoneFillet1Chamfer200,
    Route::GoneCutRemovesEdgeIntersectDisjoint,
    Route::PassBelowNonPassFillet200Intersect,
    Route::PassAboveNonPassIntersectFillet200,
    Route::WalkUpMirrorNoKeepFails,
    Route::WalkUpPatternFails,
    Route::WalkUpRibFails,
    Route::WalkUpRepeatFails,
    Route::RolledBackWalkUpFillet200,
    Route::RolledBackWalkUpIntersect,
    Route::RolledBackWalkUpCutRemovesEdgeIntersect,
];

fn route_positions(route: Route) -> &'static [bool] {
    match route {
        Route::ModifierSource
        | Route::CombineBase
        | Route::CombineTool
        | Route::CombineUpToFace
        | Route::PatternWholeSource
        | Route::PatternFeatureSeed
        | Route::MirrorSource
        | Route::MirrorOnPlane
        | Route::SketchOnFace
        | Route::FollowedEdgeUpstream
        | Route::FollowedEdgeWalkUp
        | Route::PlaneFromFaceStock
        | Route::PlaneFromFaceFrame
        | Route::PlaneMidwaySecondFace
        | Route::RevolveSketchInput
        | Route::SweepPathInput
        | Route::LoftSectionInput
        | Route::RibSketchInput
        | Route::HoleSketchInput => &[true, false],
        _ => &[true],
    }
}

fn expected_class(route: Route, on: bool) -> &'static str {
    if !on {
        return "clean";
    }
    match route {
        Route::NonPassingIntersectWalkUp
        | Route::NonPassingIntersectWithFilletWalkUp
        | Route::GoneCutRemovesEdgeIntersectDisjoint
        | Route::PassBelowNonPassFillet200Intersect
        | Route::PassAboveNonPassIntersectFillet200 => "waits for Intersect 1",
        Route::WalkUpCutBlindEmpty => "waits for Cut 1",
        Route::GoneCutRemovesEdgeFillet200 | Route::GoneFillet1Chamfer200 => "is gone",
        Route::WalkUpMirrorNoKeepFails => "waits for Mirror 1",
        _ => "clean",
    }
}

/// Returns (doc, sk, ext, optional_rollback_anchor).
fn build_route_doc(route: Route, on: bool, used: bool) -> (Document, ItemId, Option<ItemId>, Option<ItemId>) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let mut rb: Option<ItemId> = None;
    let (sk, ext) = match route {
        Route::ModifierSource => {
            if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                let res = add_follower(&mut doc, &mut engine, f, 30., used);
                assert!(doc.set_fillet(f, 200.));
                res
            } else {
                let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
                let res = add_follower(&mut doc, &mut engine, b, 30., used);
                add_unrelated_failing(&mut doc);
                res
            }
        }
        Route::CombineBase => {
            let (base, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let tool = add_box(&mut doc, [10., 30., 10.], [0., 0., 0.]);
            let cut = doc.combine(CombineMode::Cut, &[base, tool]).unwrap();
            let res = add_follower(&mut doc, &mut engine, cut, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::CombineTool => {
            let base = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (tool_base, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [20., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [20., 0., 0.]), None)
            };
            let notch = add_box(&mut doc, [6., 30., 6.], [20., 0., 0.]);
            let tool = doc.combine(CombineMode::Cut, &[tool_base, notch]).unwrap();
            let union = doc.combine(CombineMode::Union, &[base, tool]).unwrap();
            let res = add_follower(&mut doc, &mut engine, union, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::CombineUpToFace => {
            let (stock, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let (_pf, face_name) = pick_face(&doc, &mut engine, stock, [0., 10., 0.], [0., 1., 0.]);
            let tool_sk = doc.add_sketch_placed(Plane::Xz, [0., -20., 0.], [0., 0., 0.]).unwrap();
            doc.sketch_add(tool_sk, Outline::Rect { center: [-5., 0.], size: [8., 8.] }).unwrap();
            let (join, _tool) = doc.extrude_on_body(CombineMode::Union, stock, tool_sk, 5.).unwrap();
            doc.set_extrusion_end(join, ExtrusionEnd::UpToFace, Some(face_name)).unwrap();
            let res = add_follower(&mut doc, &mut engine, join, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::PatternWholeSource => {
            let (src, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [0., 0., 0.]), None)
            };
            let pat = doc.pattern(src, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 }).unwrap();
            let res = add_follower(&mut doc, &mut engine, pat, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::PatternFeatureSeed => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let hole = doc.hole(b, 4., Some(10.), FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
            let pat = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
            let res = add_follower(&mut doc, &mut engine, pat, 30., used);
            if on { assert!(doc.set_hole_pick(hole, FacePick { point: [100., 10., 0.], normal: [0., 1., 0.] })); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::MirrorSource => {
            let (src, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [30., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [30., 0., 0.]), None)
            };
            let mir = doc.mirror(src, Plane3::Yz, 0., true).unwrap();
            let res = add_follower(&mut doc, &mut engine, mir, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::MirrorOnPlane => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [60., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [60., 0., 0.]), None)
            };
            let (pf, name) = pick_face(&doc, &mut engine, ref_body, [-10., 0., 0.], [-1., 0., 0.]);
            let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(pf), offset: 0. }, vec![name]).unwrap();
            let body = add_box(&mut doc, [20., 20., 20.], [0., 0., 0.]);
            let mir = doc.mirror_on_plane(body, plane).unwrap();
            let res = add_follower(&mut doc, &mut engine, mir, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::SketchOnFace => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let (pf, name) = pick_face(&doc, &mut engine, ref_body, [0., -10., 0.], [0., -1., 0.]);
            let up_sk = doc.add_sketch(pf.plane);
            doc.attach_sketch(up_sk, ref_body, name, pf.grid, pf.plane, ([0., -10., 0.], [0., 0., 0.])).unwrap();
            doc.set_separate_body(up_sk, true);
            doc.sketch_add(up_sk, Outline::Rect { center: [0., 0.], size: [12., 12.] }).unwrap();
            let up_ext = doc.extrude(up_sk, 8.).unwrap();
            let res = add_follower(&mut doc, &mut engine, up_ext, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::FollowedEdgeUpstream => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, ref_body, 25., [0., 0.]);
            let res = add_follower(&mut doc, &mut engine, up_ext, 50., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::FollowedEdgeWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            if on { doc.fillet(b, 200., vec![]).unwrap(); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::PlaneFromFaceStock => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let (pf, name) = pick_face(&doc, &mut engine, ref_body, [0., -10., 0.], [0., -1., 0.]);
            let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(pf), offset: 5. }, vec![name]).unwrap();
            let up_sk = doc.add_sketch_on_plane(plane).unwrap();
            doc.set_separate_body(up_sk, true);
            doc.sketch_add(up_sk, Outline::Rect { center: [0., 0.], size: [14., 10.] }).unwrap();
            let up_ext = doc.extrude(up_sk, 8.).unwrap();
            let res = add_follower(&mut doc, &mut engine, up_ext, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::PlaneFromFaceFrame => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let (pf, name) = pick_face(&doc, &mut engine, ref_body, [0., -10., 0.], [0., -1., 0.]);
            let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(pf), offset: 5. }, vec![name]).unwrap();
            let healthy = add_box(&mut doc, [20., 20., 20.], [80., 0., 0.]);
            let sk = doc.add_sketch_on_plane(plane).unwrap();
            doc.set_separate_body(sk, true);
            let _c = project_edge_into(&mut doc, &mut engine, sk, healthy);
            doc.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [8., 8.] }).unwrap();
            let ext = if used { Some(doc.extrude(sk, 3.).unwrap()) } else { None };
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (sk, ext)
        }
        Route::PlaneMidwaySecondFace => {
            let box_a = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (box_b, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 60., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 60., 0.]), None)
            };
            let (pf0, n0) = pick_face(&doc, &mut engine, box_a, [0., 10., 0.], [0., 1., 0.]);
            let (pf1, n1) = pick_face(&doc, &mut engine, box_b, [0., -10., 0.], [0., -1., 0.]);
            let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Midway([pf0, pf1]), offset: 0. }, vec![n0, n1]).unwrap();
            let up_sk = doc.add_sketch_on_plane(plane).unwrap();
            doc.set_separate_body(up_sk, true);
            doc.sketch_add(up_sk, Outline::Rect { center: [0., 0.], size: [12., 12.] }).unwrap();
            let up_ext = doc.extrude(up_sk, 6.).unwrap();
            let res = add_follower(&mut doc, &mut engine, up_ext, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::RevolveSketchInput => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let rev_sk = doc.add_sketch_placed(Plane::Xy, [60., 0., 0.], [0., 0., 0.]).unwrap();
            let _c = project_edge_into(&mut doc, &mut engine, rev_sk, ref_body);
            doc.sketch_add(rev_sk, Outline::Rect { center: [12., 0.], size: [6., 10.] }).unwrap();
            let rev = doc.revolve(rev_sk, 360.).unwrap();
            let res = add_follower(&mut doc, &mut engine, rev, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::SweepPathInput => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let prof = doc.add_sketch_placed(Plane::Xy, [60., 0., 0.], [0., 0., 0.]).unwrap();
            doc.sketch_add(prof, Outline::Rect { center: [0., 0.], size: [6., 6.] }).unwrap();
            let path = doc.add_sketch_placed(Plane::Xz, [60., 0., 0.], [0., 0., 0.]).unwrap();
            let _c = project_edge_into(&mut doc, &mut engine, path, ref_body);
            doc.sketch_add_path(path, [0., 0.], &[Segment::Line { to: [0., 25.] }], &[]).unwrap();
            let sw = doc.sweep(prof, path).unwrap();
            let res = add_follower(&mut doc, &mut engine, sw, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::LoftSectionInput => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let s0 = doc.add_sketch_placed(Plane::Xy, [60., 0., 0.], [0., 0., 0.]).unwrap();
            doc.sketch_add(s0, Outline::Rect { center: [0., 0.], size: [14., 14.] }).unwrap();
            let s1 = doc.add_sketch_placed(Plane::Xy, [60., 0., 20.], [0., 0., 0.]).unwrap();
            let _c = project_edge_into(&mut doc, &mut engine, s1, ref_body);
            doc.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
            let loft = doc.loft(&[s0, s1]).unwrap();
            let res = add_follower(&mut doc, &mut engine, loft, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::RibSketchInput => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [-80., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [-80., 0., 0.]), None)
            };
            let b_sk = doc.add_sketch(Plane::Xy);
            let l_pts = [[40., 0.], [40., 6.], [6., 6.], [6., 40.], [0., 40.], [0., 0.]].map(|to| Segment::Line { to });
            doc.sketch_add_path(b_sk, [0., 0.], &l_pts, &[]).unwrap();
            let stock = doc.extrude(b_sk, 30.).unwrap();
            let rib_sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 15.], [0., 0., 0.]).unwrap();
            let _c = project_edge_into(&mut doc, &mut engine, rib_sk, ref_body);
            doc.sketch_add_path(rib_sk, [6., 25.], &[Segment::Line { to: [25., 6.] }], &[]).unwrap();
            let (kind, cand) = doc.rib_candidate_for_selection(&[stock, rib_sk], 4.).unwrap();
            engine.build(&cand).expect("validate rib");
            let rev = doc.revision();
            let rib = doc.commit_built_section(rev, &kind).unwrap();
            let res = add_follower(&mut doc, &mut engine, rib, 45., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::HoleSketchInput => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [-80., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [-80., 0., 0.]), None)
            };
            let stock = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let h_sk = doc.add_sketch_placed(Plane::Xz, [0., 10., 0.], [0., 0., 0.]).unwrap();
            let _c = project_edge_into(&mut doc, &mut engine, h_sk, ref_body);
            doc.sketch_add_point(h_sk, [0., 0.], &[]).unwrap();
            let hole = doc.hole_at_sketch_points(stock, h_sk, Default::default(), 6., Some(10.)).unwrap();
            let res = add_follower(&mut doc, &mut engine, hole, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            res
        }
        Route::TransitiveWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, b, 25., [0., 0.]);
            let res = add_follower(&mut doc, &mut engine, up_ext, 50., used);
            doc.fillet(b, 200., vec![]).unwrap();
            res
        }
        Route::NonPassingIntersectWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            res
        }
        Route::NonPassingIntersectWithFilletWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            let inter = doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            doc.fillet(inter, 1., vec![]).unwrap();
            res
        }
        Route::WalkUpChamfer200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            doc.chamfer(b, 200., vec![]).unwrap();
            res
        }
        Route::WalkUpShell50 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            doc.shell(b, 50., None).unwrap();
            res
        }
        Route::WalkUpHoleOff => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let h = doc.hole(b, 4., Some(10.), FacePick { point: [0., 0., 15.], normal: [0., 0., 1.] }).unwrap();
            assert!(doc.set_hole_pick(h, FacePick { point: [300., 0., 15.], normal: [0., 0., 1.] }));
            res
        }
        Route::WalkUpCutBlindEmpty => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let big = add_box(&mut doc, [300., 300., 300.], [0., 0., 0.]);
            doc.combine(CombineMode::Cut, &[b, big]).unwrap();
            res
        }
        Route::GoneCutRemovesEdgeFillet200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let tool = add_box(&mut doc, [10., 40., 40.], [20., 0., 0.]);
            let c = doc.combine(CombineMode::Cut, &[b, tool]).unwrap();
            doc.fillet(c, 200., vec![]).unwrap();
            res
        }
        Route::GoneFillet1Chamfer200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let f = doc.fillet(b, 1., vec![]).unwrap();
            doc.chamfer(f, 200., vec![]).unwrap();
            res
        }
        Route::GoneCutRemovesEdgeIntersectDisjoint => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let tool = add_box(&mut doc, [10., 40., 40.], [20., 0., 0.]);
            let c = doc.combine(CombineMode::Cut, &[b, tool]).unwrap();
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            doc.combine(CombineMode::Intersect, &[c, far]).unwrap();
            res
        }
        Route::PassBelowNonPassFillet200Intersect => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let f = doc.fillet(b, 200., vec![]).unwrap();
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            doc.combine(CombineMode::Intersect, &[f, far]).unwrap();
            res
        }
        Route::PassAboveNonPassIntersectFillet200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            let inter = doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            doc.fillet(inter, 200., vec![]).unwrap();
            res
        }
        Route::WalkUpMirrorNoKeepFails => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let ref_box = add_box(&mut doc, [20., 20., 20.], [100., 0., 0.]);
            let (_pf, name) = pick_face(&doc, &mut engine, ref_box, [-10., 0., 0.], [-1., 0., 0.]);
            let mir = doc.mirror_on_face(b, name).unwrap();
            assert!(doc.set_mirror(mir, Plane3::Yz, 0., false));
            res
        }
        Route::WalkUpPatternFails => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let ref_box = add_box(&mut doc, [20., 20., 20.], [100., 0., 0.]);
            let (_pf, name) = pick_face(&doc, &mut engine, ref_box, [-10., 0., 0.], [-1., 0., 0.]);
            let pat = doc.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0., 0., 0.], angle: 90., count: 2 }).unwrap();
            assert!(doc.set_pattern_axis_pick(pat, name));
            let cutter = add_box(&mut doc, [15., 40., 40.], [92., 0., 0.]);
            doc.combine(CombineMode::Cut, &[ref_box, cutter]).unwrap();
            res
        }
        Route::WalkUpRibFails => {
            let b_sk = doc.add_sketch(Plane::Xy);
            let l_pts = [[40., 0.], [40., 6.], [6., 6.], [6., 40.], [0., 40.], [0., 0.]].map(|to| Segment::Line { to });
            doc.sketch_add_path(b_sk, [0., 0.], &l_pts, &[]).unwrap();
            let stock = doc.extrude(b_sk, 30.).unwrap();
            let res = add_follower(&mut doc, &mut engine, stock, 45., used);
            let rib_sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 15.], [0., 0., 0.]).unwrap();
            doc.sketch_add_path(rib_sk, [6., 25.], &[Segment::Line { to: [25., 6.] }], &[]).unwrap();
            let (kind, cand) = doc.rib_candidate_for_selection(&[stock, rib_sk], 4.).unwrap();
            engine.build(&cand).expect("validate rib");
            let rev = doc.revision();
            let _rib = doc.commit_built_section(rev, &kind).unwrap();
            doc.set_position(rib_sk, [0., 0., 200.]);
            res
        }
        Route::WalkUpRepeatFails => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let hole = doc.hole(b, 4., Some(10.), FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
            let _pat = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
            assert!(doc.set_hole_pick(hole, FacePick { point: [300., 10., 0.], normal: [0., 1., 0.] }));
            res
        }
        Route::RolledBackWalkUpFillet200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            rb = Some(doc.fillet(b, 200., vec![]).unwrap());
            res
        }
        Route::RolledBackWalkUpIntersect => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            rb = Some(doc.combine(CombineMode::Intersect, &[b, far]).unwrap());
            res
        }
        Route::RolledBackWalkUpCutRemovesEdgeIntersect => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let tool = add_box(&mut doc, [10., 40., 40.], [20., 0., 0.]);
            let c = doc.combine(CombineMode::Cut, &[b, tool]).unwrap();
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            rb = Some(doc.combine(CombineMode::Intersect, &[c, far]).unwrap());
            res
        }
    };
    (roundtrip(doc), sk, ext, rb)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CellReading {
    class: String,
    row_text: String,
    failure_sentence: String,
    advice: String,
    edit_bar: String,
}

fn classify(row_name: &str, fail: &str) -> String {
    if row_name.contains("(waiting for ") {
        let start = row_name.find("(waiting for ").unwrap() + "(waiting for ".len();
        let end = row_name[start..].find(')').map(|i| start + i).unwrap_or(row_name.len());
        format!("waits for {}", &row_name[start..end])
    } else if fail.contains("is gone") {
        "is gone".into()
    } else if !fail.is_empty() || row_name.contains("(failed") {
        format!("failed({fail})")
    } else {
        "clean".into()
    }
}

fn read_route_cell(route: Route, on: bool, used: bool) -> CellReading {
    let (doc, sk, ext, rb) = build_route_doc(route, on, used);
    let (mut cx, mut app) = reentry::start(doc);
    settle(&mut app, &mut cx);
    if let Some(anchor) = rb {
        row(&mut app, &mut cx, anchor, 1);
        assert!(app.command(&mut cx, Command::RollBack), "rollback failed on {route:?}");
        settle(&mut app, &mut cx);
    }
    let row_text = app.s.tree_rows().into_iter()
        .find(|r| !r.heading && r.id == sk)
        .map(|r| r.name)
        .unwrap_or_else(|| "<missing>".into());
    let failure_sentence = app.s.build_failure(sk).map(|e| e.message).unwrap_or_default();
    let advice = app.s.failure_text(sk).unwrap_or_default();
    let class = classify(&row_text, &failure_sentence);
    request(&mut app, &mut cx, Toolbar, sk, ext.unwrap_or(sk));
    settle(&mut app, &mut cx);
    let edit_bar = app.status_text();
    CellReading { class, row_text, failure_sentence, advice, edit_bar }
}

fn assert_finding_pair(route: Route, expected: &str) {
    let used = read_route_cell(route, true, true);
    let free = read_route_cell(route, true, false);
    assert_eq!(used.class, expected, "{route:?} used: {used:?}");
    assert_eq!(free.class, expected, "{route:?} free: {free:?}");
    assert_eq!(free, used, "{route:?}: free sketch must read identically to used sketch");
}

#[test]
fn finding1_cut_removes_edge_under_failing_fillet() {
    assert_finding_pair(Route::GoneCutRemovesEdgeFillet200, "is gone");
}

#[test]
fn finding1_fillet1_rounds_edge_under_failing_chamfer() {
    assert_finding_pair(Route::GoneFillet1Chamfer200, "is gone");
}

#[test]
fn finding2_failing_fillet_below_disjoint_intersect() {
    assert_finding_pair(Route::PassBelowNonPassFillet200Intersect, "waits for Intersect 1");
}

/// Generated table of all routes (used and free), holding Law V (a)-(h) across
/// every non-rolled-back pair and recording the six rolled-back walk-up cells
/// (`rollwalk1`, N-533/N-534) at today's readings so `rollwalk1` sees them move.
#[test]
fn law_v_routes_used_and_free_table() {
    let mut readings: BTreeMap<(Route, bool, bool), CellReading> = BTreeMap::new();
    for &route in ROUTES {
        for &on in route_positions(route) {
            for &used in &[true, false] {
                readings.insert((route, on, used), read_route_cell(route, on, used));
            }
        }
    }
    assert_eq!(readings.len(), 114); // 57 pairs x (used, free)

    for &route in ROUTES {
        for &on in route_positions(route) {
            let used = &readings[&(route, on, true)];
            let free = &readings[&(route, on, false)];
            match route {
                // rollwalk1 (N-533/N-534):
                // - cell 1 (used): right by hand (`clean`)
                // - cell 2 (free, at rest): as main (`is gone`)
                Route::RolledBackWalkUpFillet200 => {
                    assert_eq!(used.class, "clean", "RolledBackWalkUpFillet200 used (right by hand): {used:?}");
                    assert_eq!(free.class, "is gone", "RolledBackWalkUpFillet200 free (as main): {free:?}");
                    assert_eq!(free.row_text, "Sketch 1 (failed)", "as main: {free:?}");
                }
                // - cell 3 (used): as with nothing rolled back (rollwalk1) == NonPassingIntersectWalkUp used
                // - cell 4 (free, at rest): as main (`is gone`)
                Route::RolledBackWalkUpIntersect => {
                    let twin = &readings[&(Route::NonPassingIntersectWalkUp, true, true)];
                    assert_eq!(used, twin, "RolledBackWalkUpIntersect used (as with nothing rolled back, rollwalk1)");
                    assert_eq!(free.class, "is gone", "RolledBackWalkUpIntersect free (as main): {free:?}");
                    assert_eq!(free.row_text, "Sketch 1 (failed)", "as main: {free:?}");
                }
                // - cell 5 (used): as with nothing rolled back (rollwalk1) == GoneCutRemovesEdgeIntersectDisjoint used
                // - cell 6 (free, at rest): as main (`is gone`)
                Route::RolledBackWalkUpCutRemovesEdgeIntersect => {
                    let twin = &readings[&(Route::GoneCutRemovesEdgeIntersectDisjoint, true, true)];
                    assert_eq!(used, twin, "RolledBackWalkUpCutRemovesEdgeIntersect used (as with nothing rolled back, rollwalk1)");
                    assert_eq!(free.class, "is gone", "RolledBackWalkUpCutRemovesEdgeIntersect free (as main): {free:?}");
                    assert_eq!(free.row_text, "Sketch 1 (failed)", "as main: {free:?}");
                }
                _ => {
                    let exp = expected_class(route, on);
                    assert_eq!(used.class, exp, "{route:?} on={on} used: {used:?}");
                    assert_eq!(free.class, exp, "{route:?} on={on} free: {free:?}");
                    assert_eq!(free, used, "{route:?} on={on}: free sketch must equal used sketch");
                }
            }
        }
    }

    // Free flip between rest and Edit Sketch under rollback_sketches (as main, rollwalk1, N-534).
    for route in [Route::RolledBackWalkUpFillet200, Route::RolledBackWalkUpIntersect] {
        let (doc, sk, _, anchor) = build_route_doc(route, true, false);
        let anchor = anchor.unwrap();
        let (mut cx, mut app) = reentry::start(doc);
        settle(&mut app, &mut cx);
        row(&mut app, &mut cx, anchor, 1);
        assert!(app.command(&mut cx, Command::RollBack));
        app.s.rollback_sketches.push(sk);
        settle(&mut app, &mut cx);
        let rest_row = app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == sk).unwrap().name;
        assert_eq!(rest_row, "Sketch 1 (failed)", "{route:?} flip rest (as main)");
        assert!(app.s.build_failure(sk).is_some_and(|e| e.message.contains("is gone")));
        request(&mut app, &mut cx, Toolbar, sk, sk);
        settle(&mut app, &mut cx);
        assert_eq!(app.s.rollback, Some(anchor), "{route:?} rollback stays active for rollback_sketches");
        assert!(app.s.build_failure(sk).is_none(), "{route:?} flip edit (as main)");
        assert_eq!(app.status_text(), "Pick: click an outline to edit it");
        button(&mut app, &mut cx, ids!(finish_sketch));
        settle(&mut app, &mut cx);
        assert_eq!(app.s.rollback, Some(anchor));
        assert!(app.s.build_failure(sk).is_none(), "{route:?} flip after_exit (as main)");
    }
}

#[test]
fn law_v_restored_support_refreshes_free_sketch_once() {
    for (name, (doc, sk, _)) in [
        ("WalkUp_free", walkup_doc(60., false)),
        ("Transitive_free", transitive_doc(false)),
    ] {
        let (mut cx, mut app) = reentry::start(doc);
        deliver_kind(&mut app, &mut cx, Mail::Display);
        deliver_kind(&mut app, &mut cx, Mail::Nested);
        let jobs_before_hist = app.s.gate.as_ref().unwrap().nested_jobs;
        let rev_before_hist = app.s.nested_builds.revision;
        deliver_kind(&mut app, &mut cx, Mail::History);
        let jobs_after_hist = app.s.gate.as_ref().unwrap().nested_jobs;
        let rev_after_hist = app.s.nested_builds.revision;
        deliver_kind(&mut app, &mut cx, Mail::Nested);
        let jobs_after_reply = app.s.gate.as_ref().unwrap().nested_jobs;
        let rev_after_reply = app.s.nested_builds.revision;
        assert_eq!(jobs_after_hist - jobs_before_hist, 1, "{name}: history with omission must ask once");
        assert_eq!(rev_after_hist - rev_before_hist, 1, "{name}: history with omission must refresh once");
        assert_eq!(jobs_after_reply - jobs_after_hist, 0, "{name}: reply must not trigger another refresh");
        assert_eq!(rev_after_reply - rev_after_hist, 0, "{name}: reply must not bump nested revision");
        assert!(app.s.build_failure(sk).is_none(), "{name}: {:?}", app.s.build_failure(sk));
    }

    // Off-stock unrelated failing feature must NOT refresh a free sketch (0 extra jobs).
    let (doc_off, sk_off, _, _) = build_route_doc(Route::FollowedEdgeWalkUp, false, false);
    let (mut cx, mut app) = reentry::start(doc_off);
    deliver_kind(&mut app, &mut cx, Mail::Display);
    deliver_kind(&mut app, &mut cx, Mail::Nested);
    let jobs_before = app.s.gate.as_ref().unwrap().nested_jobs;
    let rev_before = app.s.nested_builds.revision;
    deliver_kind(&mut app, &mut cx, Mail::History);
    assert_eq!(app.s.gate.as_ref().unwrap().nested_jobs - jobs_before, 0, "unrelated omission must not refresh free sketch");
    assert_eq!(app.s.nested_builds.revision - rev_before, 0, "unrelated omission must not bump nested revision");
    assert!(app.s.build_failure(sk_off).is_none());
}

fn next_rng(rng: &mut u64) -> u64 {
    *rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *rng >> 33
}

fn follow_stocks(doc: &mut Document, stocks: &[(ItemId, f64)], z: f64, y0: f64) -> ItemId {
    let mut engine = MeshEngine::new();
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0., 0., 0.]).unwrap();
    let ids: Vec<_> = stocks.iter().map(|s| s.0).collect();
    let query = doc.sketch_projection_query(sk, &ids, &HashSet::new(), &HashSet::new()).unwrap();
    let mesh = engine.build(&query).unwrap();
    let mut first = None;
    for &(stock, x) in stocks {
        let edge = mesh.sketch_edges.iter()
            .find(|e| e.unique && e.source == Some(stock) && matches!(e.curve,
                Some(ProjectedCurve::Line { a, b }) if (a[0] - x).abs() < 1e-6 && (b[0] - x).abs() < 1e-6))
            .unwrap_or_else(|| panic!("line x = {x} of {stock}"));
        let c = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
        first.get_or_insert(c);
    }
    let curve = first.unwrap();
    let x = stocks[0].1;
    let g0 = doc.sketch_geometry(sk).unwrap();
    let before: HashSet<u32> = g0.curves.iter().map(|(c, _)| *c).collect();
    let before_points: HashSet<u32> = g0.points.iter().map(|(p, _)| *p).collect();
    doc.sketch_add(sk, Outline::Rect { center: [x - 5., y0], size: [10., 10.] }).unwrap();
    let g = doc.sketch_geometry(sk).unwrap();
    let corner = g.points.iter().find(|(id, p)| !before_points.contains(id) && (p[0] - x).abs() < 1e-6 && (p[1] - y0 - 5.).abs() < 1e-6).unwrap().0;
    let sides: Vec<u32> = g.curves.iter().map(|(c, _)| *c).filter(|c| !before.contains(c)).collect();
    doc.sketch_constrain(sk, Constraint::PointOn(corner, curve)).unwrap();
    let mut fixed = 0;
    for side in sides {
        if fixed == 2 { break; }
        if doc.sketch_constrain(sk, Constraint::Length(side, 10.)).is_ok() { fixed += 1; }
    }
    sk
}

fn ch_two_parts(used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let a = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let bb = add_box(&mut doc, [20., 20., 20.], [100., 0., 0.]);
    let sk = follow_stocks(&mut doc, &[(a, 20.), (bb, 110.)], 30., 0.);
    let ext = used.then(|| doc.extrude(sk, 3.).unwrap());
    doc.fillet(a, 200., vec![]).unwrap();
    (roundtrip(doc), sk, ext)
}

fn ch_chain3(used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let s1 = follow_stocks(&mut doc, &[(b, 20.)], 30., 0.);
    let e1 = doc.extrude(s1, 3.).unwrap();
    let s2 = follow_stocks(&mut doc, &[(e1, 20.)], 40., -1.);
    let e2 = doc.extrude(s2, 3.).unwrap();
    let s3 = follow_stocks(&mut doc, &[(e2, 20.)], 50., -2.);
    let ext = used.then(|| doc.extrude(s3, 3.).unwrap());
    doc.fillet(b, 200., vec![]).unwrap();
    (roundtrip(doc), s3, ext)
}

fn ch_two_failed(used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let sk = follow_stocks(&mut doc, &[(b, 20.)], 30., 0.);
    let ext = used.then(|| doc.extrude(sk, 3.).unwrap());
    let f = doc.fillet(b, 200., vec![]).unwrap();
    doc.chamfer(f, 200., vec![]).unwrap();
    (roundtrip(doc), sk, ext)
}

fn random_round(app: &mut App, cx: &mut Cx, rng: &mut u64) {
    let end = std::time::Instant::now() + worker_failures::GATE_WAIT;
    let mut taken = 0usize;
    loop {
        let waiting = app.s.gate_waiting();
        if waiting.is_empty() {
            let busy = !app.s.root_builds.pending.is_empty()
                || !app.s.nested_builds.pending.is_empty()
                || app.s.gate_has_all(Mail::History) == Some(false);
            if !busy { break; }
            assert!(std::time::Instant::now() < end, "random round: nothing came");
            worker_notice::wait(end, format_args!("law_v random round"));
            continue;
        }
        let kind = waiting[next_rng(rng) as usize % waiting.len()];
        app.s.gate_release_some(kind, 1);
        app.handle_event(cx, &Event::Signal);
        app.s.gate_hold_all();
        taken += 1;
        assert!(taken < 500, "random round: too many messages");
    }
    settle(app, cx);
}

/// Review CH's 120 random delivery orders (two_parts, chain3, two_failed x used/free x 20 seeds).
#[test]
fn law_v_review_ch_120_random_orders() {
    let cases: [(&str, fn(bool) -> (Document, ItemId, Option<ItemId>)); 3] = [
        ("two_parts", ch_two_parts),
        ("chain3", ch_chain3),
        ("two_failed", ch_two_failed),
    ];
    let mut total = 0usize;
    for (name, make) in cases {
        for used in [true, false] {
            let (doc, sk, ext) = make(used);
            for seed in 0u64..20 {
                total += 1;
                let mut rng = 0x9e3779b97f4a7c15 ^ (seed * 7919 + 1);
                let (mut cx, mut app) = reentry::start(doc.build_snapshot());
                random_round(&mut app, &mut cx, &mut rng);
                assert!(
                    app.s.build_failure(sk).is_none(),
                    "{name} used={used} seed={seed}: unexpected failure {:?}",
                    app.s.build_failure(sk)
                );
                let row_name = app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == sk).unwrap().name;
                assert!(
                    !row_name.contains("(failed)") && !row_name.contains("(waiting"),
                    "{name} used={used} seed={seed}: bad tree row {row_name}"
                );
                row(&mut app, &mut cx, sk, 1);
                let bar = app.status_text();
                assert!(!bar.contains("is gone"), "{name} used={used} seed={seed}: bar={bar}");
                if let Some(ext_id) = ext {
                    let vol = app.s.bodies.get(&ext_id).map(|b| b.mesh.volume);
                    assert!(
                        vol.is_some_and(|v| (v - 300.).abs() < 1e-3),
                        "{name} used={used} seed={seed}: extrude vol {vol:?} != 300"
                    );
                }
            }
        }
    }
    assert_eq!(total, 120);
}

mod freeread {
    use super::*;

    #[derive(Clone, Copy, Debug)]
    enum Step { Fillet, Shell, Hole, Cut, Chamfer, Intersect }
    use Step::{Fillet, Shell, Hole, Cut, Chamfer, Intersect};

    #[derive(Clone, Copy, Debug)]
    enum Subject { Free, Used, PlaneOnly }
    use Subject::{Free, Used, PlaneOnly};

    #[derive(Clone, Copy, Debug)]
    enum Reading { Checking, Clean, Gone(u8), WaitingForIntersect }
    use Reading::{Checking, Clean, Gone, WaitingForIntersect};

    // Operations on the first stock, optional second stock, and the hand readings
    // before and after delivery. A successful Cut alone needs no stock history.
    type RouteSpec = (&'static [Step], Option<&'static [Step]>);
    const INTERIM: &[(RouteSpec, Reading, Reading)] = &[
        ((&[Fillet], None), Checking, Clean),
        ((&[Shell], None), Checking, Clean),
        ((&[Cut], None), Gone(1), Gone(1)),
        ((&[Cut, Shell], None), Checking, Gone(1)),
        ((&[Cut, Fillet, Chamfer], None), Checking, Gone(1)),
        ((&[Intersect], None), Checking, WaitingForIntersect),
        ((&[Shell, Intersect], None), Checking, WaitingForIntersect),
        ((&[], Some(&[])), Clean, Clean),
        ((&[], Some(&[Fillet])), Checking, Clean),
        ((&[Shell], Some(&[Shell])), Checking, Clean),
        ((&[], Some(&[Cut])), Gone(2), Gone(2)),
        ((&[], Some(&[Cut, Fillet])), Checking, Gone(2)),
        ((&[], Some(&[Intersect])), Checking, WaitingForIntersect),
        ((&[Fillet], Some(&[Intersect])), Checking, WaitingForIntersect),
    ];
    const SELECTION: &[RouteSpec] = &[
        (&[Fillet, Intersect], None), (&[Shell, Intersect], None), (&[Hole, Intersect], None),
        (&[Fillet], Some(&[Intersect])), (&[Intersect], None), (&[Intersect, Fillet], None),
    ];

    fn finish(doc: &mut Document, mut body: ItemId, x: f64, steps: &[Step]) -> ItemId {
        for step in steps {
            body = match step {
                Fillet => doc.fillet(body, 200., vec![]).unwrap(),
                Shell => doc.shell(body, 50., None).unwrap(),
                Chamfer => doc.chamfer(body, 200., vec![]).unwrap(),
                Hole => {
                    let pick = FacePick { point: [0., 0., 15.], normal: [0., 0., 1.] };
                    let h = doc.hole(body, 4., Some(10.), pick).unwrap();
                    assert!(doc.set_hole_pick(h, FacePick { point: [300., 0., 15.], ..pick }));
                    h
                }
                Cut => {
                    let tool = add_box(doc, [10., 40., 40.], [x, 0., 0.]);
                    doc.combine(CombineMode::Cut, &[body, tool]).unwrap()
                }
                Intersect => {
                    let far = add_box(doc, [10.; 3], [500., 0., 0.]);
                    doc.combine(CombineMode::Intersect, &[body, far]).unwrap()
                }
            };
        }
        body
    }

    fn supported((first, second): RouteSpec, subject: Subject) -> (Document, ItemId) {
        let mut doc = Document::new();
        let a = add_box(&mut doc, [40., 20., 30.], [0.; 3]);
        let mut stocks = vec![(a, 20.)];
        if second.is_some() {
            stocks.push((add_box(&mut doc, [20.; 3], [100., 0., 0.]), 110.));
        }
        let id = match subject {
            Free | Used => {
                let sk = follow_stocks(&mut doc, &stocks, 30., 0.);
                if matches!(subject, Used) { doc.extrude(sk, 3.).unwrap(); }
                finish(&mut doc, a, 20., first);
                if let Some(steps) = second { finish(&mut doc, stocks[1].0, 110., steps); }
                sk
            }
            PlaneOnly => {
                // Keep the original box face names, referenced on the finished bodies.
                let mut engine = MeshEngine::new();
                let (mut left, name) = pick_face(&doc, &mut engine, a, [20., 0., 0.], [1., 0., 0.]);
                left.target = finish(&mut doc, a, 20., first);
                let mut names = vec![name];
                let support = if let Some(steps) = second {
                    let b = stocks[1].0;
                    let (mut right, name) = pick_face(&doc, &mut engine, b, [10., 0., 0.], [1., 0., 0.]);
                    right.target = finish(&mut doc, b, 110., steps);
                    names.push(name);
                    PlaneSupport::Midway([left, right])
                } else { PlaneSupport::Face(left) };
                doc.add_reference_plane(ReferencePlane { support, offset: 0. }, names).unwrap()
            }
        };
        (roundtrip(doc), id)
    }

    fn check(app: &App, id: ItemId, expected: Reading, route: RouteSpec, subject: Subject, stage: &str) {
        let name = app.s.doc.item(id).unwrap().name.as_str();
        let (suffix, sentence) = match expected {
            Checking => (" (checking)", "Checking feature history".into()),
            Clean => ("", String::new()),
            Gone(n) => (" (failed)", match subject {
                PlaneOnly => format!("{name}: the right of Box {n} is gone. Pick a flat face."),
                _ => format!("{name}: Box {n} edge (front / right) is gone."),
            }),
            WaitingForIntersect => (" (waiting for Intersect 1)", format!(
                "{name} waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume."
            )),
        };
        let label = app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == id).unwrap().name;
        let message = app.s.build_failure(id).map(|e| e.message).unwrap_or_default();
        assert_eq!((label, message), (format!("{name}{suffix}"), sentence), "{route:?} {subject:?} {stage}");
    }

    #[test]
    fn interim_read() {
        for &(route, held, final_reading) in INTERIM {
            for subject in [Free, Used, PlaneOnly] {
                let (doc, id) = supported(route, subject);
                let (mut cx, mut app) = reentry::start(doc);
                deliver_kind(&mut app, &mut cx, Mail::Display);
                deliver_kind(&mut app, &mut cx, Mail::Nested);
                if matches!(held, Checking) {
                    assert!(app.s.history.receive.is_some(), "{route:?} {subject:?}");
                }
                check(&app, id, held, route, subject, "history held");
                settle(&mut app, &mut cx);
                check(&app, id, final_reading, route, subject, "history delivered");
            }
        }
    }

    #[test]
    fn selection_read() {
        for &route in SELECTION {
            for subject in [Free, Used, PlaneOnly] {
                let (doc, id) = supported(route, subject);
                let (mut cx, mut app) = reentry::start(doc);
                settle(&mut app, &mut cx);
                check(&app, id, WaitingForIntersect, route, subject, "opening");
                let rows = app.s.tree_rows();
                let sentences = |app: &App| rows.iter().map(|r| app.s.build_failure(r.id).map(|e| e.message)).collect::<Vec<_>>();
                let before = sentences(&app);
                for pass in 1..=2 {
                    for (index, r) in rows.iter().enumerate() {
                        if pass == 2 && (r.heading || before[index].is_none()) { continue; }
                        click_row_at(&mut app, &mut cx, index, 1);
                        settle(&mut app, &mut cx);
                        let after = app.s.tree_rows();
                        assert!(after[index].selected, "{route:?} {subject:?} {}", r.name);
                        check(&app, id, WaitingForIntersect, route, subject, &r.name);
                        assert!(after.iter().map(|r| &r.name).eq(rows.iter().map(|r| &r.name)));
                        assert_eq!(sentences(&app), before, "{route:?} {subject:?} {}", r.name);
                    }
                }
            }
        }
    }
}
