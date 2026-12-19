//! Law V (a), (c), (f), (g) (decisions N-459, N-485, N-496):
//! - (f) Late pre-omission nested answers carrying `sketch_error` do not mark a
//!   history-covered sketch failed in any delivery order.
//! - (a), (c) `evaluated_inputs` resolves followed edges via `Document::projection_stock`,
//!   so a free sketch waits on a failing non-passing walked-up feature instead of "is gone".
//! - (g) `restored_support` re-asks a free projected-edge sketch once when its
//!   followed stock's history arrives with a left-out set, and not again on reply.
use super::*;
use solid_engine::{
    Constraint, Engine, FacePick, MeshEngine, Outline, PickName, Plane, Plane3, ProjectedCurve,
    Segment,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, PatternKind, PlaneFace, PlaneSupport,
    ReferencePlane, Shape, ShapeKind,
};
use std::collections::HashSet;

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

fn roundtrip(doc: Document) -> Document {
    Document::from_json(&doc.to_json()).expect("roundtrip")
}

fn walkup_doc(width: f64, used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 30.], [0., 0., 0.]).unwrap();
    let query = doc.sketch_projection_query(sk, &[b], &HashSet::new(), &HashSet::new()).unwrap();
    let mesh = engine.build(&query).unwrap();
    let edge = mesh.sketch_edges.iter()
        .find(|e| e.unique && e.source == Some(b) && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[0] - 20.).abs() < 1e-3 && (b[0] - 20.).abs() < 1e-3))
        .expect("front/right edge at x=20");
    let c_ref = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    doc.sketch_add(sk, Outline::Rect { center: [15., 0.], size: [10., 10.] }).unwrap();
    let g0 = doc.sketch_geometry(sk).unwrap();
    let sk_ref = features::sketch(&doc, sk).unwrap();
    let p_br = g0.points.iter().find(|(pid, p)| !sk_ref.is_part_point(*pid) && (p[0] - 20.).abs() < 1e-3 && (p[1] + 5.).abs() < 1e-3).unwrap().0;
    let rect_curves: Vec<u32> = g0.curves.iter().filter(|(cid, _)| !sk_ref.is_part_curve(*cid) && sk_ref.datum_axis(*cid).is_none()).map(|(cid, _)| *cid).collect();
    doc.sketch_constrain(sk, Constraint::PointOn(p_br, c_ref)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[0], 10.)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[1], 10.)).unwrap();
    let ext = if used { Some(doc.extrude(sk, 3.).unwrap()) } else { None };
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

#[derive(Clone, Copy, Debug)]
enum Route {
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
    TransitiveWalkUp,
    NonPassingIntersectWalkUp,
    NonPassingIntersectWithFilletWalkUp,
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
];

fn build_free_route_doc(route: Route, on: bool) -> (Document, ItemId) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let sk = match route {
        Route::ModifierSource => {
            if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                let (sk, _) = add_follower(&mut doc, &mut engine, f, 30., false);
                assert!(doc.set_fillet(f, 200.));
                sk
            } else {
                let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
                let (sk, _) = add_follower(&mut doc, &mut engine, b, 30., false);
                add_unrelated_failing(&mut doc);
                sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, cut, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, union, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, join, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
        }
        Route::PatternWholeSource => {
            let (src, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [0., 0., 0.]), None)
            };
            let pat = doc.pattern(src, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 }).unwrap();
            let (sk, _) = add_follower(&mut doc, &mut engine, pat, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
        }
        Route::PatternFeatureSeed => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let hole = doc.hole(b, 4., Some(10.), FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
            let pat = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
            let (sk, _) = add_follower(&mut doc, &mut engine, pat, 30., false);
            if on { assert!(doc.set_hole_pick(hole, FacePick { point: [100., 10., 0.], normal: [0., 1., 0.] })); } else { add_unrelated_failing(&mut doc); }
            sk
        }
        Route::MirrorSource => {
            let (src, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [30., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [30., 0., 0.]), None)
            };
            let mir = doc.mirror(src, Plane3::Yz, 0., true).unwrap();
            let (sk, _) = add_follower(&mut doc, &mut engine, mir, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, mir, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, up_ext, 40., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
        }
        Route::FollowedEdgeUpstream => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, ref_body, 25., [0., 0.]);
            let (sk, _) = add_follower(&mut doc, &mut engine, up_ext, 50., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
        }
        Route::FollowedEdgeWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (sk, _) = add_follower(&mut doc, &mut engine, b, 30., false);
            if on { doc.fillet(b, 200., vec![]).unwrap(); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, up_ext, 40., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, up_ext, 40., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, rev, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, sw, 40., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, loft, 40., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, rib, 45., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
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
            let (sk, _) = add_follower(&mut doc, &mut engine, hole, 30., false);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            sk
        }
        Route::TransitiveWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, b, 25., [0., 0.]);
            let (sk, _) = add_follower(&mut doc, &mut engine, up_ext, 50., false);
            if on { doc.fillet(b, 200., vec![]).unwrap(); } else { add_unrelated_failing(&mut doc); }
            sk
        }
        Route::NonPassingIntersectWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (sk, _) = add_follower(&mut doc, &mut engine, b, 30., false);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            sk
        }
        Route::NonPassingIntersectWithFilletWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (sk, _) = add_follower(&mut doc, &mut engine, b, 30., false);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            let inter = doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            doc.fillet(inter, 1., vec![]).unwrap();
            sk
        }
    };
    (roundtrip(doc), sk)
}

#[test]
fn law_v_free_sketch_all_routes_and_non_passing_wait() {
    let mut cells = 0usize;
    for &route in ROUTES {
        for &on in &[true, false] {
            if matches!(route, Route::TransitiveWalkUp | Route::NonPassingIntersectWalkUp | Route::NonPassingIntersectWithFilletWalkUp) && !on {
                continue;
            }
            cells += 1;
            let (doc, sk) = build_free_route_doc(route, on);
            let (mut cx, mut app) = reentry::start(doc);
            settle(&mut app, &mut cx);
            let row_name = app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == sk).unwrap().name;
            row(&mut app, &mut cx, sk, 1);
            let bar = app.status_text();
            if matches!(route, Route::NonPassingIntersectWalkUp | Route::NonPassingIntersectWithFilletWalkUp) {
                let cause = app.s.failed_input(sk).map(|i| i.name.as_str());
                assert_eq!(cause, Some("Intersect 1"), "{route:?}: wrong failed_input {cause:?}");
                assert_eq!(row_name, "Sketch 1 (waiting for Intersect 1)", "{route:?}: row={row_name}");
                let fail = app.s.build_failure(sk).expect("must wait on Intersect 1").message;
                assert!(fail.contains("waits for Intersect 1") && !fail.contains("is gone"), "{route:?}: {fail}");
                assert!(bar.contains("waits for Intersect 1") && !bar.contains("is gone"), "{route:?}: bar={bar}");
            } else {
                assert!(
                    app.s.build_failure(sk).is_none(),
                    "{route:?} on={on}: unexpected failure: {:?}",
                    app.s.build_failure(sk)
                );
                assert!(
                    !row_name.contains("(failed)") && !row_name.contains("(waiting"),
                    "{route:?} on={on}: bad tree row {row_name}"
                );
                assert!(!bar.contains("is gone"), "{route:?} on={on}: bar said 'is gone': {bar}");
            }
        }
    }
    assert_eq!(cells, 41); // 19 routes x 2 + TransitiveWalkUp + 2 non-passing Intersect cases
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
    let (doc_off, sk_off) = build_free_route_doc(Route::FollowedEdgeWalkUp, false);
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
