//! Temporary Round 3 measurement probe (removed before commit).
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

const REPORT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1";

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

#[derive(Clone, Copy, Debug)]
enum R3Route {
    // Original 19 routes (on)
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
    // Original 3 extra
    TransitiveWalkUp,
    NonPassingIntersectWalkUp,
    NonPassingIntersectWithFilletWalkUp,
    // Reviewer walk-ups
    WalkUpChamfer200,
    WalkUpShell50,
    WalkUpHoleOff,
    WalkUpCutBlindEmpty,
    // Truly gone under failing passable & non-passing
    GoneCutRemovesEdgeFillet200,
    GoneFillet1Chamfer200,
    GoneCutRemovesEdgeIntersectDisjoint,
    // Passable below & above non-passing
    PassBelowNonPassFillet200Intersect,
    PassAboveNonPassIntersectFillet200,
    // Not run by reviewer
    RolledBackWalkUpFillet200,
    RolledBackWalkUpIntersect,
    RolledBackWalkUpCutRemovesEdgeIntersect,
    WalkUpMirrorNoKeepFails,
    WalkUpPatternFails,
    WalkUpRibFails,
    WalkUpRepeatFails,
}

const R3_ROUTES: &[R3Route] = &[
    R3Route::ModifierSource,
    R3Route::CombineBase,
    R3Route::CombineTool,
    R3Route::CombineUpToFace,
    R3Route::PatternWholeSource,
    R3Route::PatternFeatureSeed,
    R3Route::MirrorSource,
    R3Route::MirrorOnPlane,
    R3Route::SketchOnFace,
    R3Route::FollowedEdgeUpstream,
    R3Route::FollowedEdgeWalkUp,
    R3Route::PlaneFromFaceStock,
    R3Route::PlaneFromFaceFrame,
    R3Route::PlaneMidwaySecondFace,
    R3Route::RevolveSketchInput,
    R3Route::SweepPathInput,
    R3Route::LoftSectionInput,
    R3Route::RibSketchInput,
    R3Route::HoleSketchInput,
    R3Route::TransitiveWalkUp,
    R3Route::NonPassingIntersectWalkUp,
    R3Route::NonPassingIntersectWithFilletWalkUp,
    R3Route::WalkUpChamfer200,
    R3Route::WalkUpShell50,
    R3Route::WalkUpHoleOff,
    R3Route::WalkUpCutBlindEmpty,
    R3Route::GoneCutRemovesEdgeFillet200,
    R3Route::GoneFillet1Chamfer200,
    R3Route::GoneCutRemovesEdgeIntersectDisjoint,
    R3Route::PassBelowNonPassFillet200Intersect,
    R3Route::PassAboveNonPassIntersectFillet200,
    R3Route::RolledBackWalkUpFillet200,
    R3Route::RolledBackWalkUpIntersect,
    R3Route::RolledBackWalkUpCutRemovesEdgeIntersect,
    R3Route::WalkUpMirrorNoKeepFails,
    R3Route::WalkUpPatternFails,
    R3Route::WalkUpRibFails,
    R3Route::WalkUpRepeatFails,
];

fn expected_class(route: R3Route, on: bool) -> &'static str {
    if !on {
        return "clean";
    }
    match route {
        R3Route::NonPassingIntersectWalkUp
        | R3Route::NonPassingIntersectWithFilletWalkUp
        | R3Route::GoneCutRemovesEdgeIntersectDisjoint
        | R3Route::PassBelowNonPassFillet200Intersect
        | R3Route::PassAboveNonPassIntersectFillet200 => "waits for Intersect 1",
        R3Route::WalkUpCutBlindEmpty => "waits for Cut 1",
        R3Route::GoneCutRemovesEdgeFillet200 | R3Route::GoneFillet1Chamfer200 => "is gone",
        R3Route::WalkUpMirrorNoKeepFails => "waits for Mirror 1",
        // Rolled-back: note Part 1 is rolled back before Intersect 1; let's state hand class:
        // when Part 1 is rolled back to Box 1, the visible stock is Box 1 (clean);
        // when Part 1 is rolled back to Cut 1 (which removed edge), the visible stock is Cut 1 (is gone).
        // (Let's observe whether used vs free disagree under Part 1 rollback!)
        R3Route::RolledBackWalkUpFillet200 | R3Route::RolledBackWalkUpIntersect => "clean",
        R3Route::RolledBackWalkUpCutRemovesEdgeIntersect => "is gone",
        _ => "clean",
    }
}

/// Returns (doc, sk, ext, optional_rollback_anchor).
fn build_r3_doc(route: R3Route, on: bool, used: bool) -> (Document, ItemId, Option<ItemId>, Option<ItemId>) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let mut rb: Option<ItemId> = None;
    let (sk, ext) = match route {
        R3Route::ModifierSource => {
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
        R3Route::CombineBase => {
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
        R3Route::CombineTool => {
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
        R3Route::CombineUpToFace => {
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
        R3Route::PatternWholeSource => {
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
        R3Route::PatternFeatureSeed => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let hole = doc.hole(b, 4., Some(10.), FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
            let pat = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
            let res = add_follower(&mut doc, &mut engine, pat, 30., used);
            if on { assert!(doc.set_hole_pick(hole, FacePick { point: [100., 10., 0.], normal: [0., 1., 0.] })); } else { add_unrelated_failing(&mut doc); }
            res
        }
        R3Route::MirrorSource => {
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
        R3Route::MirrorOnPlane => {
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
        R3Route::SketchOnFace => {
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
        R3Route::FollowedEdgeUpstream => {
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
        R3Route::FollowedEdgeWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            if on { doc.fillet(b, 200., vec![]).unwrap(); } else { add_unrelated_failing(&mut doc); }
            res
        }
        R3Route::PlaneFromFaceStock => {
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
        R3Route::PlaneFromFaceFrame => {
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
            let ext = used.then(|| doc.extrude(sk, 3.).unwrap());
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (sk, ext)
        }
        R3Route::PlaneMidwaySecondFace => {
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
        R3Route::RevolveSketchInput => {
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
        R3Route::SweepPathInput => {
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
        R3Route::LoftSectionInput => {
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
        R3Route::RibSketchInput => {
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
        R3Route::HoleSketchInput => {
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
        R3Route::TransitiveWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, b, 25., [0., 0.]);
            let res = add_follower(&mut doc, &mut engine, up_ext, 50., used);
            doc.fillet(b, 200., vec![]).unwrap();
            res
        }
        R3Route::NonPassingIntersectWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            res
        }
        R3Route::NonPassingIntersectWithFilletWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            let inter = doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            doc.fillet(inter, 1., vec![]).unwrap();
            res
        }
        R3Route::WalkUpChamfer200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            doc.chamfer(b, 200., vec![]).unwrap();
            res
        }
        R3Route::WalkUpShell50 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            doc.shell(b, 50., None).unwrap();
            res
        }
        R3Route::WalkUpHoleOff => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let h = doc.hole(b, 4., Some(10.), FacePick { point: [0., 0., 15.], normal: [0., 0., 1.] }).unwrap();
            assert!(doc.set_hole_pick(h, FacePick { point: [300., 0., 15.], normal: [0., 0., 1.] }));
            res
        }
        R3Route::WalkUpCutBlindEmpty => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let big = add_box(&mut doc, [300., 300., 300.], [0., 0., 0.]);
            doc.combine(CombineMode::Cut, &[b, big]).unwrap();
            res
        }
        R3Route::GoneCutRemovesEdgeFillet200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let tool = add_box(&mut doc, [10., 40., 40.], [20., 0., 0.]);
            let c = doc.combine(CombineMode::Cut, &[b, tool]).unwrap();
            doc.fillet(c, 200., vec![]).unwrap();
            res
        }
        R3Route::GoneFillet1Chamfer200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let f = doc.fillet(b, 1., vec![]).unwrap();
            doc.chamfer(f, 200., vec![]).unwrap();
            res
        }
        R3Route::GoneCutRemovesEdgeIntersectDisjoint => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let tool = add_box(&mut doc, [10., 40., 40.], [20., 0., 0.]);
            let c = doc.combine(CombineMode::Cut, &[b, tool]).unwrap();
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            doc.combine(CombineMode::Intersect, &[c, far]).unwrap();
            res
        }
        R3Route::PassBelowNonPassFillet200Intersect => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let f = doc.fillet(b, 200., vec![]).unwrap();
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            doc.combine(CombineMode::Intersect, &[f, far]).unwrap();
            res
        }
        R3Route::PassAboveNonPassIntersectFillet200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            let inter = doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            doc.fillet(inter, 200., vec![]).unwrap();
            res
        }
        R3Route::RolledBackWalkUpFillet200 => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let f = doc.fillet(b, 200., vec![]).unwrap();
            rb = Some(f);
            res
        }
        R3Route::RolledBackWalkUpIntersect => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            let inter = doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            rb = Some(inter);
            res
        }
        R3Route::RolledBackWalkUpCutRemovesEdgeIntersect => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let tool = add_box(&mut doc, [10., 40., 40.], [20., 0., 0.]);
            let c = doc.combine(CombineMode::Cut, &[b, tool]).unwrap();
            let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
            let inter = doc.combine(CombineMode::Intersect, &[c, far]).unwrap();
            rb = Some(inter);
            res
        }
        R3Route::WalkUpMirrorNoKeepFails => {
            // Box 1 followed by Sketch 1; Mirror(keep=false) on a face from ref_box (not on Box 1) -> Mirror 1 (!can_pass) fails on its own.
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let ref_box = add_box(&mut doc, [20., 20., 20.], [100., 0., 0.]);
            let (_pf, name) = pick_face(&doc, &mut engine, ref_box, [-10., 0., 0.], [-1., 0., 0.]);
            let mir = doc.mirror_on_face(b, name).unwrap();
            assert!(doc.set_mirror(mir, Plane3::Yz, 0., false));
            res
        }
        R3Route::WalkUpPatternFails => {
            // Whole-body circular pattern referencing a face that is later removed -> Pattern fails (can_pass).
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
        R3Route::WalkUpRibFails => {
            // L-extrude followed by Sketch 1; Rib added on it, then rib sketch moved off the body -> Rib fails (can_pass).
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
        R3Route::WalkUpRepeatFails => {
            // Box 1 followed by Sketch 1; Hole 1 -> Pattern (repeat, whole_body=false); Hole 1 moved off body -> Hole 1 & repeat fail (can_pass).
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let res = add_follower_x20(&mut doc, &mut engine, b, used);
            let hole = doc.hole(b, 4., Some(10.), FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
            let _pat = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
            assert!(doc.set_hole_pick(hole, FacePick { point: [300., 10., 0.], normal: [0., 1., 0.] }));
            res
        }
    };
    (roundtrip(doc), sk, ext, rb)
}

fn classify(row_name: &str, fail: &str) -> String {
    if row_name.contains("(waiting for ") {
        let start = row_name.find("(waiting for ").unwrap() + "(waiting for ".len();
        let end = row_name[start..].find(')').map(|i| start + i).unwrap_or(row_name.len());
        format!("waits for {}", &row_name[start..end])
    } else if fail.contains("is gone") {
        "is gone".into()
    } else if row_name.contains("(failed)") || !fail.is_empty() {
        format!("failed({fail})")
    } else {
        "clean".into()
    }
}

#[test]
fn measure_round3_routes() {
    let tag = std::env::var("R3_TAG").unwrap_or_else(|_| "before".into());
    let mut tsv = String::from(
        "route\tpos\tmode\texpected\tactual_class\thas_expected\tfree_eq_used\trow_text\tfailure_sentence\tadvice\tedit_bar\n",
    );
    let mut cell_data: BTreeMap<(String, bool, bool), (String, String, String, String, String, String)> = BTreeMap::new();

    for &route in R3_ROUTES {
        let positions: &[bool] = if matches!(
            route,
            R3Route::ModifierSource
                | R3Route::CombineBase
                | R3Route::CombineTool
                | R3Route::CombineUpToFace
                | R3Route::PatternWholeSource
                | R3Route::PatternFeatureSeed
                | R3Route::MirrorSource
                | R3Route::MirrorOnPlane
                | R3Route::SketchOnFace
                | R3Route::FollowedEdgeUpstream
                | R3Route::FollowedEdgeWalkUp
                | R3Route::PlaneFromFaceStock
                | R3Route::PlaneFromFaceFrame
                | R3Route::PlaneMidwaySecondFace
                | R3Route::RevolveSketchInput
                | R3Route::SweepPathInput
                | R3Route::LoftSectionInput
                | R3Route::RibSketchInput
                | R3Route::HoleSketchInput
        ) {
            &[true, false]
        } else {
            &[true]
        };

        for &on in positions {
            for &used in &[true, false] {
                let (doc, sk, ext, rb) = build_r3_doc(route, on, used);
                let (mut cx, mut app) = reentry::start(doc);
                settle(&mut app, &mut cx);
                if let Some(anchor) = rb {
                    row(&mut app, &mut cx, anchor, 1);
                    assert!(app.command(&mut cx, Command::RollBack), "rollback failed on {route:?}");
                    settle(&mut app, &mut cx);
                }
                let row_name = app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == sk).map(|r| r.name).unwrap_or_else(|| "<missing>".into());
                if matches!(route, R3Route::WalkUpMirrorNoKeepFails | R3Route::WalkUpPatternFails | R3Route::WalkUpRibFails | R3Route::WalkUpRepeatFails) {
                    let fails: Vec<String> = app.s.failures.iter().filter_map(|(id, e)| {
                        app.s.doc.item(*id).map(|i| format!("{}: {}", i.name, e.message))
                    }).collect();
                    eprintln!("R3CHECK[{tag}] {route:?} used={used} failures={fails:?}");
                }
                let fail = app.s.build_failure(sk).map(|e| e.message).unwrap_or_default();
                let advice = app.s.failure_text(sk).unwrap_or_default();
                let actual = classify(&row_name, &fail);

                // Press Edit Sketch and capture bar after opening.
                request(&mut app, &mut cx, Toolbar, sk, ext.unwrap_or(sk));
                settle(&mut app, &mut cx);
                let edit_bar = app.status_text();

                cell_data.insert(
                    (format!("{route:?}"), on, used),
                    (expected_class(route, on).to_owned(), actual, row_name, fail, advice, edit_bar),
                );
            }
        }
    }

    let (mut total, mut has_exp_ok, mut eq_pairs, mut diff_pairs) = (0usize, 0usize, 0usize, 0usize);
    for ((rname, on, used), (exp, actual, row_name, fail, advice, edit_bar)) in &cell_data {
        let other = &cell_data[&(rname.clone(), *on, !*used)];
        let free_eq_used = actual == &other.1
            && row_name == &other.2
            && fail == &other.3
            && advice == &other.4
            && edit_bar == &other.5;
        let has_exp = actual == exp;
        total += 1;
        if has_exp { has_exp_ok += 1; }
        if *used {
            if free_eq_used { eq_pairs += 1; } else { diff_pairs += 1; }
        }
        let pos = if *on { "on" } else { "off" };
        let mode = if *used { "used" } else { "free" };
        let clean = |s: &str| s.replace('\t', " ").replace('\n', " ");
        let line = format!(
            "{rname}\t{pos}\t{mode}\t{exp}\t{actual}\t{has_exp}\t{free_eq_used}\t{}\t{}\t{}\t{}",
            clean(row_name), clean(fail), clean(advice), clean(edit_bar)
        );
        if !has_exp || !free_eq_used {
            eprintln!("R3DIFF[{tag}]\t{line}");
        }
        tsv.push_str(&line);
        tsv.push('\n');
    }
    eprintln!("R3SUMMARY[{tag}]\tcells={total}\thas_expected={has_exp_ok}/{total}\teq_pairs={eq_pairs}\tdiff_pairs={diff_pairs}");
    std::fs::write(format!("{REPORT_DIR}/round3_routes_{tag}.tsv"), tsv).unwrap();
}
