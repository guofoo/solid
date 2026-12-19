//! Temporary Stage 2 pre-repair measurement probe (removed before commit).
use solid_engine::{
    Constraint, Engine, FacePick, MeshEngine, Outline, PickName, Plane, Plane3, ProjectedCurve,
    Segment,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, PatternKind, PlaneFace, PlaneSupport,
    ReferencePlane, Shape, ShapeKind,
};
use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::process::Command;

const REPORT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1";

fn add_box(doc: &mut Document, size: [f64; 3], pos: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(
        id,
        Shape::Box {
            width: size[0],
            height: size[1],
            depth: size[2],
        },
    );
    doc.set_position(id, pos);
    id
}

fn add_unrelated_failing(doc: &mut Document) -> ItemId {
    let b = add_box(doc, [5., 5., 5.], [250., 80., 0.]);
    doc.fillet(b, 200., vec![]).unwrap()
}

fn pick_face(
    doc: &Document,
    engine: &mut MeshEngine,
    body: ItemId,
    at: [f64; 3],
    normal: [f64; 3],
) -> (PlaneFace, PickName) {
    let mesh = engine.build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let fi = mesh.face_at(at, normal).expect("face_at");
    let (name, grid, plane) = mesh.sketch_support(fi as usize).expect("sketch_support");
    (
        PlaneFace {
            target: body,
            grid,
            plane,
        },
        name,
    )
}

fn project_edge_into(
    doc: &mut Document,
    engine: &mut MeshEngine,
    sketch: ItemId,
    stock: ItemId,
) -> solid_engine::CurveId {
    let query = doc
        .sketch_projection_query(sketch, &[stock], &HashSet::new(), &HashSet::new())
        .expect("projection query");
    let mesh = engine.build(&query).expect("build projection query");
    let edge = mesh
        .sketch_edges
        .iter()
        .find(|e| {
            e.unique
                && e.source == Some(stock)
                && matches!(e.curve, Some(ProjectedCurve::Line { .. }))
        })
        .or_else(|| {
            mesh.sketch_edges
                .iter()
                .find(|e| e.unique && e.source == Some(stock) && e.curve.is_some())
        })
        .expect("no unique projectable edge on stock");
    let curves = doc
        .convert_edges(sketch, std::slice::from_ref(edge), true)
        .expect("convert_edges");
    curves[0]
}

fn box_with_edge_fillet(
    doc: &mut Document,
    size: [f64; 3],
    pos: [f64; 3],
    radius: f64,
) -> (ItemId, ItemId) {
    let b = add_box(doc, size, pos);
    let edge = [size[0] * 0.5, size[1] * 0.5, 0.];
    let f = doc.fillet(b, radius, vec![edge]).unwrap();
    (b, f)
}

fn projected_extrude_body(
    doc: &mut Document,
    engine: &mut MeshEngine,
    src: ItemId,
    z: f64,
    rect_center: [f64; 2],
) -> (ItemId, ItemId) {
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0., 0., 0.]).unwrap();
    let _c = project_edge_into(doc, engine, sk, src);
    doc.sketch_add(
        sk,
        Outline::Rect {
            center: rect_center,
            size: [14., 10.],
        },
    )
    .unwrap();
    let ext = doc.extrude(sk, 8.).unwrap();
    (sk, ext)
}

fn add_follower(
    doc: &mut Document,
    engine: &mut MeshEngine,
    stock: ItemId,
    z: f64,
    used: bool,
) -> (ItemId, Option<ItemId>) {
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., z], [0., 0., 0.]).unwrap();
    let _c = project_edge_into(doc, engine, sk, stock);
    doc.sketch_add(
        sk,
        Outline::Rect {
            center: [0., 0.],
            size: [8., 8.],
        },
    )
    .unwrap();
    let ext = if used { Some(doc.extrude(sk, 3.).unwrap()) } else { None };
    (sk, ext)
}

fn roundtrip(doc: Document) -> Document {
    Document::from_json(&doc.to_json()).expect("roundtrip")
}

/// Build the canonical 1(i) walk-up document:
/// Box 1 (40x20x30 at origin -> resized to `width`x20x30),
/// Sketch 1 on XY at z=30 following front/right edge (x = +20 initially, moves to x = width/2),
/// with a 10x10 rectangle whose right side is tied to the followed edge and fixed width 10 and height 10
/// (or PointOn + Length 10 + Length 10), extruded height 3 -> hand volume = 10 * 10 * 3 = 300 mm^3,
/// hand bounds X: [width/2 - 10, width/2], Y: [-5, 5], Z: [30, 33].
/// Then Fillet 1 (r=200) on Box 1.
fn walkup_doc(width: f64, used: bool) -> (Document, ItemId, ItemId, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 30.], [0., 0., 0.]).unwrap();
    let query = doc
        .sketch_projection_query(sk, &[b], &HashSet::new(), &HashSet::new())
        .unwrap();
    let mesh = engine.build(&query).unwrap();
    let edge = mesh
        .sketch_edges
        .iter()
        .find(|e| {
            e.unique
                && e.source == Some(b)
                && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[0] - 20.).abs() < 1e-3 && (b[0] - 20.).abs() < 1e-3)
        })
        .expect("front/right edge at x=20");
    let c_ref = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    doc.sketch_add(
        sk,
        Outline::Rect {
            center: [15., 0.],
            size: [10., 10.],
        },
    )
    .unwrap();
    let g0 = doc.sketch_geometry(sk).unwrap();
    // Constrain bottom-right corner to followed line, top-left/bottom-left width=10, height=10, y_bottom=-5.
    let p_br = g0
        .points
        .iter()
        .find(|(id, p)| !doc.item(sk).unwrap().sketch_is_part_point(*id) && (p[0] - 20.).abs() < 1e-3 && (p[1] + 5.).abs() < 1e-3)
        .unwrap()
        .0;
    // Find horizontal & vertical lines of the rect (curves 1..=4).
    doc.sketch_constrain(sk, Constraint::PointOn(p_br, c_ref)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(1, 10.)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(2, 10.)).unwrap();
    let ext = if used { Some(doc.extrude(sk, 3.).unwrap()) } else { None };
    if (width - 40.).abs() > 1e-9 {
        doc.set_shape(
            b,
            Shape::Box {
                width,
                height: 20.,
                depth: 30.,
            },
        );
    }
    let f = doc.fillet(b, 200., vec![[width * 0.5, 10., 0.]]).unwrap();
    (roundtrip(doc), b, f, sk, ext)
}

trait ItemExt {
    fn sketch_is_part_point(&self, p: u32) -> bool;
}
impl ItemExt for solid_model::Item {
    fn sketch_is_part_point(&self, p: u32) -> bool {
        match &self.kind {
            solid_model::Kind::Sketch(s) => s.is_part_point(p),
            _ => false,
        }
    }
}

#[test]
fn measure_1_i_fault_in_model() {
    let mut engine = MeshEngine::new();
    for width in [40., 60.] {
        let (doc, b, f, sk, ext) = walkup_doc(width, true);
        let ext = ext.unwrap();
        let h_part1 = doc.build_history(f, &mut engine, &|| false).unwrap();
        let h_part2 = doc.build_history(ext, &mut engine, &|| false).unwrap();
        eprintln!("=== 1(i) width={width} ===");
        eprintln!("Part 1 (root={f}) omitted={:?}", h_part1.omitted);
        for id in [b, f] {
            let r = h_part1.rows.get(&id);
            let vol = r.and_then(|r| r.mesh.as_ref()).map(|m| m.volume);
            let bounds = r.and_then(|r| r.mesh.as_ref()).and_then(|m| m.exact_bounds);
            let reason = r.and_then(|r| r.reason());
            let waiting = r.and_then(|r| r.waiting_for);
            eprintln!("  row {id} ({}): vol={vol:?} bounds={bounds:?} waiting={waiting:?} reason={reason:?}", doc.item(id).unwrap().name);
        }
        eprintln!("Part 2 (root={ext}) omitted={:?}", h_part2.omitted);
        for id in [sk, ext] {
            let r = h_part2.rows.get(&id);
            let vol = r.and_then(|r| r.mesh.as_ref()).map(|m| m.volume);
            let bounds = r.and_then(|r| r.mesh.as_ref()).and_then(|m| m.exact_bounds);
            let reason = r.and_then(|r| r.reason());
            let waiting = r.and_then(|r| r.waiting_for);
            eprintln!("  row {id} ({}): vol={vol:?} bounds={bounds:?} waiting={waiting:?} reason={reason:?}", doc.item(id).unwrap().name);
        }
        // Hand figures: Box = width*20*30 (24000 / 36000); Extrude 1 = 10*10*3 = 300 mm^3,
        // bounds X=[width/2-10, width/2], Y=[-5, 5], Z=[30, 33].
        eprintln!(
            "  HAND: Box vol={} Extrude 1 vol=300.0 bounds=[[{}, -5.0, 30.0], [{}, 5.0, 33.0]]",
            width * 20. * 30.,
            width * 0.5 - 10.,
            width * 0.5
        );
    }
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
];

fn build_route_doc(route: Route, on: bool, used: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    match route {
        Route::ModifierSource => {
            if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                let (sk, ext) = add_follower(&mut doc, &mut engine, f, 30., used);
                assert!(doc.set_fillet(f, 200.));
                (roundtrip(doc), sk, ext)
            } else {
                let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
                let (sk, ext) = add_follower(&mut doc, &mut engine, b, 30., used);
                add_unrelated_failing(&mut doc);
                (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, cut, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, union, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, join, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
        }
        Route::PatternWholeSource => {
            let (src, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [0., 0., 0.]), None)
            };
            let pat = doc.pattern(src, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 }).unwrap();
            let (sk, ext) = add_follower(&mut doc, &mut engine, pat, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
        }
        Route::PatternFeatureSeed => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let hole = doc.hole(b, 4., Some(10.), FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] }).unwrap();
            let pat = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
            let (sk, ext) = add_follower(&mut doc, &mut engine, pat, 30., used);
            if on {
                assert!(doc.set_hole_pick(hole, FacePick { point: [100., 10., 0.], normal: [0., 1., 0.] }));
            } else {
                add_unrelated_failing(&mut doc);
            }
            (roundtrip(doc), sk, ext)
        }
        Route::MirrorSource => {
            let (src, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [20., 20., 20.], [30., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [20., 20., 20.], [30., 0., 0.]), None)
            };
            let mir = doc.mirror(src, Plane3::Yz, 0., true).unwrap();
            let (sk, ext) = add_follower(&mut doc, &mut engine, mir, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, mir, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, up_ext, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
        }
        Route::FollowedEdgeUpstream => {
            let (ref_body, fail_id) = if on {
                let (_b, f) = box_with_edge_fillet(&mut doc, [40., 20., 30.], [0., 0., 0.], 0.5);
                (f, Some(f))
            } else {
                (add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]), None)
            };
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, ref_body, 25., [0., 0.]);
            let (sk, ext) = add_follower(&mut doc, &mut engine, up_ext, 50., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
        }
        Route::FollowedEdgeWalkUp => {
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (sk, ext) = add_follower(&mut doc, &mut engine, b, 30., used);
            if on { doc.fillet(b, 200., vec![[20., 10., 0.]]).unwrap(); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, up_ext, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, up_ext, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, rev, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, sw, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, loft, 40., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, rib, 45., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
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
            let (sk, ext) = add_follower(&mut doc, &mut engine, hole, 30., used);
            if let Some(f) = fail_id { assert!(doc.set_fillet(f, 200.)); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
        }
        Route::TransitiveWalkUp => {
            // (iii): Box 1 -> Sketch A (owner=Box 1) -> Extrude A; Sketch S follows Extrude A;
            // THEN failing Fillet 1 added on Box 1!
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, b, 25., [0., 0.]);
            let (sk, ext) = add_follower(&mut doc, &mut engine, up_ext, 50., used);
            if on { doc.fillet(b, 200., vec![[20., 10., 0.]]).unwrap(); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
        }
        Route::NonPassingIntersectWalkUp => {
            // (iv): Box 1 -> Sketch S (owner=Box 1) -> Extrude S (if used);
            // THEN disjoint Intersect(Box 1, BoxFar) added on Box 1 (fails and !can_pass!).
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (sk, ext) = add_follower(&mut doc, &mut engine, b, 30., used);
            if on {
                let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
                doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
            } else {
                add_unrelated_failing(&mut doc);
            }
            (roundtrip(doc), sk, ext)
        }
    }
}

#[test]
fn measure_1_ii_iii_iv_routes() {
    let mut engine = MeshEngine::new();
    let mut tsv = String::from(
        "route\tpos\tmode\tdoc_omitted\thist_omitted\tsk_row_status\tsk_waiting\tsk_reason\text_vol\tq_omit_ok\tmatches_q_omit\tfalse_failure\n",
    );
    let mut false_failures_19_on = 0usize;
    let mut false_failures_all = 0usize;
    for &route in ROUTES {
        for &on in &[true, false] {
            // Only test `on` for the extra two routes (or both).
            if matches!(route, Route::TransitiveWalkUp | Route::NonPassingIntersectWalkUp) && !on {
                continue;
            }
            for &used in &[true, false] {
                let (doc, sk, ext) = build_route_doc(route, on, used);
                // Collect whole-document omitted across all body roots.
                let mut doc_omitted = HashSet::new();
                for root in doc.roots().into_iter().filter(|r| r.is_body()) {
                    if let Some(h) = doc.build_history(root.id, &mut engine, &|| false) {
                        doc_omitted.extend(h.omitted);
                    }
                }
                let q_omit = doc
                    .sketch_projection_query(sk, &[], &HashSet::new(), &doc_omitted)
                    .unwrap();
                let q_omit_ok = engine
                    .build(&q_omit)
                    .is_ok_and(|m| m.sketch_error.is_none());

                let (hist_omitted, sk_status, sk_waiting, sk_reason, ext_vol) = if let Some(ext_id) = ext {
                    let h = doc.build_history(ext_id, &mut engine, &|| false).unwrap();
                    let mut ho: Vec<_> = h.omitted.iter().copied().collect();
                    ho.sort_unstable();
                    let (st, w, r) = match h.rows.get(&sk) {
                        None => ("ok(absent)", None, String::new()),
                        Some(row) => (
                            if row.waiting_for.is_some() {
                                "waiting"
                            } else if row.failure.is_some() {
                                "failed"
                            } else {
                                "ok"
                            },
                            row.waiting_for,
                            row.reason().unwrap_or("").to_owned(),
                        ),
                    };
                    let vol = h
                        .rows
                        .get(&ext_id)
                        .and_then(|r| r.mesh.as_ref())
                        .map(|m| format!("{:.3}", m.volume))
                        .unwrap_or_else(|| "-".into());
                    (ho, st, w, r, vol)
                } else {
                    // Free sketch: evaluated via drawing_plane_in_history with doc_omitted (nested job).
                    let plane = doc.drawing_plane_in_history(sk, &doc_omitted).unwrap();
                    let (st, r) = match engine.build(&plane) {
                        Ok(m) if m.sketch_error.is_none() => ("ok(nested)", String::new()),
                        Ok(m) => ("failed(nested)", m.sketch_error.as_ref().unwrap().message.clone()),
                        Err(e) => ("failed(nested)", e.message),
                    };
                    let mut ho: Vec<_> = doc_omitted.iter().copied().collect();
                    ho.sort_unstable();
                    (ho, st, None, r, "-".into())
                };
                let mut d_o: Vec<_> = doc_omitted.iter().copied().collect();
                d_o.sort_unstable();
                let hist_ok = sk_status.starts_with("ok");
                let matches_q = hist_ok == q_omit_ok;
                let false_fail = q_omit_ok && !hist_ok;
                if false_fail {
                    false_failures_all += 1;
                    if on && !matches!(route, Route::TransitiveWalkUp | Route::NonPassingIntersectWalkUp) {
                        false_failures_19_on += 1;
                    }
                }
                let pos = if on { "on" } else { "off" };
                let mode = if used { "used" } else { "free" };
                let line = format!(
                    "{route:?}\t{pos}\t{mode}\t{d_o:?}\t{hist_omitted:?}\t{sk_status}\t{sk_waiting:?}\t{}\t{ext_vol}\t{q_omit_ok}\t{matches_q}\t{false_fail}",
                    sk_reason.replace('\t', " ").replace('\n', " ")
                );
                eprintln!("M1ROW\t{line}");
                tsv.push_str(&line);
                tsv.push('\n');
            }
        }
    }
    eprintln!("M1SUMMARY\tfalse_failures_19_on={false_failures_19_on}\tfalse_failures_all={false_failures_all}");
    let out = std::env::var("M1_OUT").unwrap_or_else(|_| format!("{REPORT_DIR}/stage2-measure1-after.tsv"));
    std::fs::write(&out, tsv).unwrap();
}

#[test]
fn measure_1_v_scan_tracked() {
    let root_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let list = Command::new("git")
        .arg("-C")
        .arg(&root_dir)
        .args(["ls-files", "-z", "--", "*.solid"])
        .output()
        .unwrap();
    assert!(list.status.success());
    let list = String::from_utf8(list.stdout).unwrap();
    let paths: Vec<String> = list.split_terminator('\0').map(str::to_owned).collect();
    let total = paths.len();
    let out_name = std::env::var("SCAN_OUT").unwrap_or_else(|_| format!("{REPORT_DIR}/scan-before.tsv"));
    eprintln!("Scanning {total} tracked .solid files -> {out_name}");

    // Split across 4 threads (matching RUST_TEST_THREADS=4).
    let threads = 4usize;
    let chunk_size = (total + threads - 1) / threads;
    let chunks: Vec<Vec<String>> = paths.chunks(chunk_size).map(|c| c.to_vec()).collect();

    let results: Vec<BTreeMap<String, Vec<String>>> = std::thread::scope(|s| {
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                let root_dir = root_dir.clone();
                s.spawn(move || {
                    let mut engine = MeshEngine::new();
                    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
                    for rel in chunk {
                        let full = root_dir.join(&rel);
                        let text = match std::fs::read_to_string(&full) {
                            Ok(t) => t,
                            Err(e) => {
                                map.insert(rel.clone(), vec![format!("{rel}\t-\t-\t-\tread_err\t-\t-\t-\t{e}")]);
                                continue;
                            }
                        };
                        let doc = match Document::from_json(&text) {
                            Ok(d) => d,
                            Err(e) => {
                                map.insert(rel.clone(), vec![format!("{rel}\t-\t-\t-\tparse_err\t-\t-\t-\t{}", e.replace('\t', " "))]);
                                continue;
                            }
                        };
                        let mut rows_out = Vec::new();
                        let roots: Vec<ItemId> = doc.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).collect();
                        for r_id in roots {
                            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
                            let stop = || std::time::Instant::now() >= deadline;
                            match doc.build_history(r_id, &mut engine, &stop) {
                                None => {
                                    rows_out.push(format!("{rel}\t{r_id}\t{r_id}\t{}\ttimeout\t-\t-\t-\t30s", doc.item(r_id).unwrap().name));
                                }
                                Some(h) => {
                                    let mut ids: Vec<ItemId> = h.rows.keys().copied().collect();
                                    ids.sort_unstable();
                                    for id in ids {
                                        let row = &h.rows[&id];
                                        let name = doc.item(id).map(|i| i.name.as_str()).unwrap_or("?");
                                        let omitted = h.omitted.contains(&id);
                                        let status = if row.waiting_for.is_some() {
                                            "waiting"
                                        } else if row.failure.is_some() {
                                            if row.mesh.is_some() { "failed_passed" } else { "failed" }
                                        } else if row.mesh.is_some() {
                                            "built"
                                        } else {
                                            "empty"
                                        };
                                        let wf = row.waiting_for.map(|w| w.to_string()).unwrap_or_else(|| "-".into());
                                        let vol = row.mesh.as_ref().map(|m| format!("{:.6}", m.volume)).unwrap_or_else(|| "-".into());
                                        let reason = row.reason().unwrap_or("").replace('\t', " ").replace('\n', " ");
                                        rows_out.push(format!("{rel}\t{r_id}\t{id}\t{name}\t{status}\t{wf}\t{omitted}\t{vol}\t{reason}"));
                                    }
                                }
                            }
                        }
                        map.insert(rel, rows_out);
                    }
                    map
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });

    let mut file = std::fs::File::create(&out_name).unwrap();
    writeln!(file, "file\troot\tid\tname\tstatus\twaiting_for\tomitted\tvolume\treason").unwrap();
    let (mut files_ok, mut rows_total, mut built, mut failed, mut failed_passed, mut waiting, mut timeouts, mut parse_errs) =
        (0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut merged: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for m in results {
        merged.extend(m);
    }
    for (_rel, lines) in merged {
        files_ok += 1;
        for l in lines {
            rows_total += 1;
            let status = l.split('\t').nth(4).unwrap_or("");
            match status {
                "built" => built += 1,
                "failed" => failed += 1,
                "failed_passed" => failed_passed += 1,
                "waiting" => waiting += 1,
                "timeout" => timeouts += 1,
                "parse_err" | "read_err" => parse_errs += 1,
                _ => {}
            }
            writeln!(file, "{l}").unwrap();
        }
    }
    eprintln!("SCAN_SUMMARY\tfiles={files_ok}\trows={rows_total}\tbuilt={built}\tfailed={failed}\tfailed_passed={failed_passed}\twaiting={waiting}\ttimeouts={timeouts}\tparse_errs={parse_errs}");
}
