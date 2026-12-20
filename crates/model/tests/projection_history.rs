//! Law V (decision N-459): history evaluates what a sketch follows on the same
//! walked-up stock the projection reads, omitting failing pass-through features
//! there and waiting on failing non-passing features instead of reporting "is gone".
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

/// Follower sketch with an 8 x 8 rectangle extruded 3 mm -> hand volume = 8 * 8 * 3 = 192 mm^3.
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

/// Canonical walk-up document:
/// - Box 1: `width` x 20 x 30 at origin -> hand volume = width * 20 * 30 mm^3
///   (24,000 mm^3 at 40 wide; 36,000 mm^3 at 60 wide).
/// - Sketch 1 on XY at z=30 following Box 1's front/right edge (x = width/2),
///   with a 10 x 10 rectangle tied to it (bottom-right on followed edge, width=10, height=10).
/// - Extrude 1: height 3 -> hand volume = 10 * 10 * 3 = 300 mm^3,
///   hand bounds [[width/2 - 10, -5, 30], [width/2, 5, 33]].
/// - Fillet 1: radius 200 on Box 1's right/top edge -> fails and passes Box 1 on.
fn walkup_doc(width: f64) -> (Document, ItemId, ItemId, ItemId, ItemId) {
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
    let solid_model::Kind::Sketch(sk_ref) = &doc.item(sk).unwrap().kind else {
        unreachable!()
    };
    let p_br = g0
        .points
        .iter()
        .find(|(id, p)| !sk_ref.is_part_point(*id) && (p[0] - 20.).abs() < 1e-3 && (p[1] + 5.).abs() < 1e-3)
        .unwrap()
        .0;
    let rect_curves: Vec<u32> = g0
        .curves
        .iter()
        .filter(|(cid, _)| !sk_ref.is_part_curve(*cid) && sk_ref.datum_axis(*cid).is_none())
        .map(|(cid, _)| *cid)
        .collect();
    doc.sketch_constrain(sk, Constraint::PointOn(p_br, c_ref)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[0], 10.)).unwrap();
    doc.sketch_constrain(sk, Constraint::Length(rect_curves[1], 10.)).unwrap();
    let ext = doc.extrude(sk, 3.).unwrap();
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

#[test]
fn walk_up_failing_fillet_omitted_in_follower_history() {
    let mut engine = MeshEngine::new();
    for width in [40., 60.] {
        let hand_box_vol = width * 20. * 30.; // 24,000 mm^3 at 40; 36,000 mm^3 at 60
        let hand_ext_vol = 10. * 10. * 3.; // 300 mm^3
        let hand_ext_bounds = [[width * 0.5 - 10., -5., 30.], [width * 0.5, 5., 33.]];

        let (doc, b, f, sk, ext) = walkup_doc(width);

        let h1 = doc.build_history(f, &mut engine, &|| false).unwrap();
        assert!(h1.omitted.contains(&f), "width={width}: Part 1 omits Fillet 1");
        let box_mesh = h1.rows[&b].mesh.as_ref().expect("Box 1 built");
        assert!((box_mesh.volume - hand_box_vol).abs() < 1e-3, "Box 1 vol {}", box_mesh.volume);
        let fil_row = &h1.rows[&f];
        assert!(fil_row.failure.is_some() && fil_row.waiting_for.is_none());
        let fil_mesh = fil_row.mesh.as_ref().expect("Fillet 1 passes Box 1 on");
        assert!((fil_mesh.volume - hand_box_vol).abs() < 1e-3);

        let h2 = doc.build_history(ext, &mut engine, &|| false).unwrap();
        assert!(
            h2.omitted.contains(&f),
            "width={width}: Part 2 history must omit failing Fillet 1 on followed stock"
        );
        assert!(
            h2.rows.get(&sk).is_none(),
            "width={width}: Sketch 1 must not fail, got {:?}",
            h2.rows.get(&sk).and_then(|r| r.reason())
        );
        let ext_row = &h2.rows[&ext];
        assert!(
            ext_row.failure.is_none() && ext_row.waiting_for.is_none(),
            "width={width}: Extrude 1 failed: {:?}",
            ext_row.reason()
        );
        let ext_mesh = ext_row.mesh.as_ref().expect("Extrude 1 built");
        assert!(
            (ext_mesh.volume - hand_ext_vol).abs() < 1e-3,
            "width={width}: Extrude 1 vol {} != {hand_ext_vol}",
            ext_mesh.volume
        );
        let bounds = ext_mesh.exact_bounds.expect("Extrude 1 exact_bounds");
        for axis in 0..3 {
            assert!(
                (bounds[0][axis] - hand_ext_bounds[0][axis]).abs() < 1e-3
                    && (bounds[1][axis] - hand_ext_bounds[1][axis]).abs() < 1e-3,
                "width={width}: Extrude 1 bounds {bounds:?} != {hand_ext_bounds:?}"
            );
        }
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
            let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
            let (_up_sk, up_ext) = projected_extrude_body(&mut doc, &mut engine, b, 25., [0., 0.]);
            let (sk, ext) = add_follower(&mut doc, &mut engine, up_ext, 50., used);
            if on { doc.fillet(b, 200., vec![[20., 10., 0.]]).unwrap(); } else { add_unrelated_failing(&mut doc); }
            (roundtrip(doc), sk, ext)
        }
    }
}

#[test]
fn all_routes_follow_stock_with_omissions() {
    let mut engine = MeshEngine::new();
    let hand_vol = 8. * 8. * 3.; // 192 mm^3
    let mut cells = 0usize;
    for &route in ROUTES {
        for &on in &[true, false] {
            for &used in &[true, false] {
                cells += 1;
                let (doc, sk, ext) = build_route_doc(route, on, used);
                let mut doc_omitted = HashSet::new();
                for root in doc.roots().into_iter().filter(|r| r.is_body()) {
                    let h = doc.build_history(root.id, &mut engine, &|| false).unwrap();
                    doc_omitted.extend(h.omitted);
                }
                let q_omit = doc
                    .sketch_projection_query(sk, &[], &HashSet::new(), &doc_omitted)
                    .unwrap();
                let q_mesh = engine.build(&q_omit).expect("q_omit builds");
                assert!(
                    q_mesh.sketch_error.is_none(),
                    "{route:?} on={on} used={used}: q_omit failed: {:?}",
                    q_mesh.sketch_error
                );

                if let Some(ext_id) = ext {
                    let h = doc.build_history(ext_id, &mut engine, &|| false).unwrap();
                    assert!(
                        h.rows.get(&sk).is_none(),
                        "{route:?} on={on} used={used}: sketch row failed in history: {:?}",
                        h.rows.get(&sk).and_then(|r| r.reason())
                    );
                    let row = &h.rows[&ext_id];
                    assert!(
                        row.failure.is_none() && row.waiting_for.is_none(),
                        "{route:?} on={on} used={used}: extrude failed: {:?}",
                        row.reason()
                    );
                    let mesh = row.mesh.as_ref().expect("extrude mesh");
                    assert!(
                        (mesh.volume - hand_vol).abs() < 1e-3,
                        "{route:?} on={on} used={used}: vol {} != {hand_vol}",
                        mesh.volume
                    );
                } else {
                    let plane = doc.drawing_plane_in_history(sk, &doc_omitted).unwrap();
                    let mesh = engine.build(&plane).expect("free nested build");
                    assert!(
                        mesh.sketch_error.is_none(),
                        "{route:?} on={on} used={used}: free sketch error: {:?}",
                        mesh.sketch_error
                    );
                }
            }
        }
    }
    assert_eq!(cells, 80); // (19 routes + TransitiveWalkUp) x 2 (on/off) x 2 (used/free)
}

#[test]
fn non_passing_walk_up_failure_makes_sketch_wait_not_is_gone() {
    let mut engine = MeshEngine::new();
    for with_modifier_above in [false, true] {
        let mut doc = Document::new();
        let b = add_box(&mut doc, [40., 20., 30.], [0., 0., 0.]);
        let (sk, ext) = add_follower(&mut doc, &mut engine, b, 30., true);
        let ext = ext.unwrap();
        let far = add_box(&mut doc, [10., 10., 10.], [500., 0., 0.]);
        let inter = doc.combine(CombineMode::Intersect, &[b, far]).unwrap();
        if with_modifier_above {
            doc.fillet(inter, 1., vec![]).unwrap();
        }
        let doc = roundtrip(doc);

        let h = doc.build_history(ext, &mut engine, &|| false).unwrap();
        let sk_row = h.rows.get(&sk).expect("sketch row must wait for failed Intersect");
        let sk_reason = sk_row.reason().unwrap_or("");
        assert_eq!(
            sk_row.waiting_for,
            Some(inter),
            "with_modifier_above={with_modifier_above}: expected waiting_for=Some({inter}), got {:?} ({sk_reason})",
            sk_row.waiting_for
        );
        assert!(
            sk_reason.contains("waits for Intersect 1") && !sk_reason.contains("is gone"),
            "with_modifier_above={with_modifier_above}: unexpected sketch reason: {sk_reason}"
        );
        let ext_row = &h.rows[&ext];
        assert_eq!(ext_row.waiting_for, Some(inter));
        assert!(!ext_row.reason().unwrap_or("").contains("is gone"));
    }
}

#[test]
fn built_walk_up_stock_that_removes_edge_still_says_is_gone() {
    let mut engine = MeshEngine::new();
    let mut doc = Document::new();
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
    doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap();
    doc.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [8., 8.] }).unwrap();
    let ext = doc.extrude(sk, 3.).unwrap();
    // Cut away the entire x >= 10 slice of Box 1: Cut 1 builds cleanly, removing the x=20 edge.
    let cutter = add_box(&mut doc, [30., 40., 50.], [25., 0., 0.]);
    let cut = doc.combine(CombineMode::Cut, &[b, cutter]).unwrap();
    let doc = roundtrip(doc);

    let h_cut = doc.build_history(cut, &mut engine, &|| false).unwrap();
    assert!(h_cut.rows[&cut].failure.is_none(), "Cut 1 must build cleanly");

    let h = doc.build_history(ext, &mut engine, &|| false).unwrap();
    let sk_row = h.rows.get(&sk).expect("Sketch 1 must report lost edge");
    assert_eq!(sk_row.waiting_for, None, "built stock removing edge is not a wait");
    let reason = sk_row.reason().unwrap_or("");
    assert!(reason.contains("is gone"), "expected 'is gone', got: {reason}");
}
