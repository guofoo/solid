//! Temporary measurement probe for repeatin1 stage 1 (Parts A & B).
//! Writes full TSV tables to the report folder; removed before hand-back.

use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, Outline, PickName, Plane, Plane3,
    ProjectedCurve, Segment, SurfaceName, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind,
    PlaneFace, PlaneSupport, ReferencePlane,
};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const OUT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1";

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let solid = doc.tagged_solid_of(id).expect("solid");
    let m = engine
        .build_within(&solid, CPU)
        .unwrap_or_else(|e| panic!("build {id}: {}", e.message));
    assert!(m.exact, "not exact for {id}");
    m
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

fn fmt_surface(s: &SurfaceName) -> String {
    let mut out = format!("{}:{}", s.item, s.role);
    if let Some(c) = s.curve {
        out.push_str(&format!("#c{c}"));
    }
    if !s.parents.is_empty() {
        let ps: Vec<_> = s.parents.iter().map(fmt_surface).collect();
        out.push_str(&format!("[{}]", ps.join(",")));
    }
    out
}

fn fmt_pick(p: &PickName) -> String {
    let fs: Vec<_> = p.faces.iter().map(fmt_surface).collect();
    let mut out = format!("faces=({})", fs.join(" | "));
    if !p.ends.is_empty() {
        let es: Vec<_> = p
            .ends
            .iter()
            .map(|e| {
                let ss: Vec<_> = e.iter().map(fmt_surface).collect();
                format!("{{{}}}", ss.join(","))
            })
            .collect();
        out.push_str(&format!(" ends=[{}]", es.join(";")));
    }
    out
}

fn same_pick_structure(a: &PickName, b: &PickName) -> bool {
    a.faces == b.faces && a.ends == b.ends && a.piece_beside == b.piece_beside
}

/// Candidate document-only rule: items whose faces are wrapped in `instance 0` of `wrapper`.
fn repeated_items_for(doc: &Document, body: ItemId, whole_body: bool) -> HashSet<ItemId> {
    fn collect_body_subtree(doc: &Document, id: ItemId, out: &mut HashSet<ItemId>) {
        let Some(item) = doc.item(id) else { return };
        if !item.is_body() {
            return;
        }
        if !out.insert(id) {
            return;
        }
        for inp in doc.inputs_of(id) {
            collect_body_subtree(doc, inp.id, out);
        }
    }
    let mut out = HashSet::new();
    if whole_body {
        collect_body_subtree(doc, body, &mut out);
        return out;
    }
    // Feature mode: walk down any existing feature-mode repeats to find seed.
    let mut cur = body;
    loop {
        let Some(item) = doc.item(cur) else {
            return out;
        };
        if item.suppressed {
            // A suppressed seed or suppressed inner feature repeat makes nothing (`patterns.rs:278`).
            return out;
        }
        if item.kind.whole_body() == Some(false) {
            let Some(inp) = doc.inputs_of(cur).first().map(|i| i.id) else {
                return out;
            };
            cur = inp;
            continue;
        }
        match &item.kind {
            Kind::Combine {
                mode: CombineMode::Union | CombineMode::Cut,
                inputs,
                ..
            } => {
                for &tool in inputs.iter().skip(1) {
                    collect_body_subtree(doc, tool, &mut out);
                }
            }
            Kind::Hole { .. } | Kind::Rib { .. } => {
                out.insert(item.id);
            }
            _ => {}
        }
        return out;
    }
}

fn qualify_surface(f: &mut SurfaceName, repeat_id: u64, repeated: &HashSet<ItemId>) {
    if f.role.starts_with("instance ")
        || f.role.starts_with("outline ")
        || f.role == "section"
    {
        return;
    }
    if repeated.contains(&f.item) {
        f.parents.push(SurfaceName {
            item: repeat_id,
            role: "instance 0".into(),
            curve: None,
            parents: vec![],
        });
        f.parents.sort();
        return;
    }
    for p in &mut f.parents {
        qualify_surface(p, repeat_id, repeated);
    }
    f.parents.sort();
}

fn apply_rule(pick: &PickName, repeat_id: u64, repeated: &HashSet<ItemId>) -> PickName {
    let mut out = pick.clone();
    for f in &mut out.faces {
        qualify_surface(f, repeat_id, repeated);
    }
    if out.faces.len() == 2 && out.faces[0] > out.faces[1] {
        out.faces.swap(0, 1);
        if out.curve_labels.len() == 2 {
            out.curve_labels.swap(0, 1);
        }
    }
    for (slot, end) in out.ends.iter_mut().enumerate() {
        let beside = (slot == 0 && out.faces.len() == 1)
            .then(|| {
                out.piece_beside.and_then(|i| end.get(i)).map(|f| {
                    let mut c = f.clone();
                    qualify_surface(&mut c, repeat_id, repeated);
                    c
                })
            })
            .flatten();
        for f in end.iter_mut() {
            qualify_surface(f, repeat_id, repeated);
        }
        end.sort();
        end.dedup();
        if let Some(target) = beside {
            out.piece_beside = end.iter().position(|f| f == &target);
        }
    }
    if out.faces.len() == 2 && out.corner_first().is_none() {
        out.ends.sort();
    }
    out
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

#[derive(Clone, Copy, Debug)]
enum Rep {
    Linear1D,
    Linear2D,
    Circular,
    Mirror,
}

#[derive(Clone, Copy, Debug)]
enum TargetKind {
    RepeatedOnly,
    RestOfBody,
    BetweenTwo,
    MergedMirrorCut,
    MergedTouchingLinear,
}

#[derive(Clone, Copy, Debug)]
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
    DerivedBlendChamfer,
}

struct StockGeom {
    body: ItemId,
    /// Face only repeated feature made
    rep_face: (P3, P3),
    /// Edge only repeated feature made
    rep_edge: P3,
    /// Second straight edge on repeated face (for HoleTwoEdges)
    rep_edge2: Option<(P3, P3)>,
    /// Face of rest of body (plate top)
    rest_face: Option<(P3, P3)>,
    /// Edge of rest of body (plate outer top edge)
    rest_edge: Option<P3>,
    /// Second straight edge of rest of body
    rest_edge2: Option<P3>,
    /// Edge between repeated feature and rest of body
    between_edge: Option<P3>,
    /// Second edge on rest face near repeated feature (for HoleTwoEdges between)
    between_edge2: Option<P3>,
    /// Point on rest face near between_edge for HoleTwoEdges
    between_hole_pt: Option<P3>,
    /// Whether feature mode repeat is supported on this stock
    can_feature_repeat: bool,
    /// For merged cases: face & edge that merge under Mirror at x=-17 or Linear x=+10
    merged_face: Option<(P3, P3)>,
    merged_edge: Option<P3>,
    merged_unmerged_edge: Option<P3>,
}

fn make_plate(doc: &mut Document, h: f64) -> ItemId {
    let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    doc.try_sketch_add(
        s,
        Outline::Rect {
            center: [0., 0.],
            size: [100., 100.],
        },
    )
    .unwrap();
    doc.extrude(s, h).unwrap()
}

fn make_boss(doc: &mut Document, engine: &mut MeshEngine) -> ItemId {
    let plate = make_plate(doc, 10.);
    let m = build_exact(engine, doc, plate);
    let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(top).unwrap();
    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation))
        .unwrap();
    doc.try_sketch_add(
        sk,
        Outline::Rect {
            center: to_local(fr, [-20., -15., 10.]),
            size: [10., 10.],
        },
    )
    .unwrap();
    doc.extrude_on_body(CombineMode::Union, plate, sk, 10.)
        .unwrap()
        .0
}

fn make_stock(doc: &mut Document, engine: &mut MeshEngine, stock: Stock) -> StockGeom {
    match stock {
        Stock::Boss => {
            let body = make_boss(doc, engine);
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
                can_feature_repeat: true,
                merged_face: Some(([-22., -15., 20.], [0., 0., 1.])),
                merged_edge: Some([-22., -20., 20.]),
                merged_unmerged_edge: Some([-25., -15., 20.]),
            }
        }
        Stock::Pocket => {
            let plate = make_plate(doc, 20.);
            let m = build_exact(engine, doc, plate);
            let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation))
                .unwrap();
            doc.try_sketch_add(
                sk,
                Outline::Rect {
                    center: to_local(fr, [-20., -15., 20.]),
                    size: [10., 10.],
                },
            )
            .unwrap();
            let body = doc
                .extrude_on_body(CombineMode::Cut, plate, sk, -8.)
                .unwrap()
                .0;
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
                can_feature_repeat: true,
                merged_face: None,
                merged_edge: None,
                merged_unmerged_edge: None,
            }
        }
        Stock::Hole => {
            let plate = make_plate(doc, 20.);
            let m = build_exact(engine, doc, plate);
            let at = FacePick {
                point: [-20., -15., 20.],
                normal: [0., 0., 1.],
            };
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
                can_feature_repeat: true,
                merged_face: None,
                merged_edge: None,
                merged_unmerged_edge: None,
            }
        }
        Stock::Rib => {
            let plate = make_plate(doc, 10.);
            let sk = doc
                .add_sketch_placed(Plane::Xz, [0., -15., 0.], [0.; 3])
                .unwrap();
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
            let kind = Kind::Rib {
                source: plate,
                sketch: sk,
                thickness: 2.,
                flipped: false,
            };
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
                can_feature_repeat: true,
                merged_face: None,
                merged_edge: None,
                merged_unmerged_edge: None,
            }
        }
        Stock::WholeBody => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(
                s,
                Outline::Rect {
                    center: [-20., -15.],
                    size: [16., 16.],
                },
            )
            .unwrap();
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
                can_feature_repeat: false,
                merged_face: Some(([-24., -15., 20.], [0., 0., 1.])),
                merged_edge: Some([-24., -23., 20.]),
                merged_unmerged_edge: Some([-28., -15., 20.]),
            }
        }
        Stock::BossInLinear => {
            let boss = make_boss(doc, engine);
            let p = doc
                .pattern(
                    boss,
                    PatternKind::Linear {
                        axis: Axis::X,
                        spacing: 30.,
                        count: 2,
                    },
                )
                .unwrap();
            doc.set_whole_body(p, false);
            StockGeom {
                body: p,
                rep_face: ([-20., -15., 20.], [0., 0., 1.]),
                rep_edge: [-15., -15., 20.],
                rep_edge2: Some(([-15., -15., 20.], [-20., -10., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]),
                between_edge: Some([-15., -15., 10.]),
                between_edge2: Some([-20., -10., 10.]),
                between_hole_pt: Some([-5., -5., 10.]),
                can_feature_repeat: true,
                merged_face: None,
                merged_edge: None,
                merged_unmerged_edge: None,
            }
        }
        Stock::BossInMirror => {
            let boss = make_boss(doc, engine);
            let m = doc
                .mirror_with_mode(boss, Plane3::Xz, 0., true, false)
                .unwrap();
            StockGeom {
                body: m,
                rep_face: ([-20., -15., 20.], [0., 0., 1.]),
                rep_edge: [-15., -15., 20.],
                rep_edge2: Some(([-15., -15., 20.], [-20., -10., 20.])),
                rest_face: Some(([35., 35., 10.], [0., 0., 1.])),
                rest_edge: Some([50., 0., 10.]),
                rest_edge2: Some([0., 50., 10.]),
                between_edge: Some([-15., -15., 10.]),
                between_edge2: Some([-20., -10., 10.]),
                between_hole_pt: Some([-5., -5., 10.]),
                can_feature_repeat: true,
                merged_face: None,
                merged_edge: None,
                merged_unmerged_edge: None,
            }
        }
        Stock::HoleInLinear => {
            let g = make_stock(doc, engine, Stock::Hole);
            let p = doc
                .pattern(
                    g.body,
                    PatternKind::Linear {
                        axis: Axis::X,
                        spacing: 30.,
                        count: 2,
                    },
                )
                .unwrap();
            doc.set_whole_body(p, false);
            StockGeom { body: p, ..g }
        }
        Stock::WholeInLinear => {
            let g = make_stock(doc, engine, Stock::WholeBody);
            let p = doc
                .pattern(
                    g.body,
                    PatternKind::Linear {
                        axis: Axis::X,
                        spacing: 30.,
                        count: 2,
                    },
                )
                .unwrap();
            StockGeom { body: p, ..g }
        }
    }
}

fn create_repeat(
    doc: &mut Document,
    body: ItemId,
    rep: Rep,
    whole_body: bool,
    wide: bool,
    merged: Option<TargetKind>,
    stock: Stock,
) -> Option<ItemId> {
    if let Some(TargetKind::MergedMirrorCut) = merged {
        return doc.mirror_with_mode(body, Plane3::Yz, -17., true, whole_body);
    }
    if let Some(TargetKind::MergedTouchingLinear) = merged {
        let p = doc.pattern(
            body,
            PatternKind::Linear {
                axis: Axis::X,
                spacing: 10.,
                count: 2,
            },
        )?;
        if !whole_body {
            doc.set_whole_body(p, false);
        } else if doc.item(p)?.kind.whole_body() != Some(true) {
            doc.set_whole_body(p, true);
        }
        return Some(p);
    }
    let step = if wide { 120. } else { 30. };
    match rep {
        Rep::Linear1D => {
            let p = doc.pattern(
                body,
                PatternKind::Linear {
                    axis: Axis::X,
                    spacing: step,
                    count: 2,
                },
            )?;
            if doc.item(p)?.kind.whole_body() != Some(whole_body) {
                doc.set_whole_body(p, whole_body);
            }
            Some(p)
        }
        Rep::Linear2D => {
            let p = doc.pattern(
                body,
                PatternKind::LinearGrid {
                    axis: Some(Axis::X),
                    spacing: step,
                    count: 2,
                    second: PatternDirection {
                        axis: Axis::Y,
                        spacing: step,
                        count: 2,
                    },
                },
            )?;
            if doc.item(p)?.kind.whole_body() != Some(whole_body) {
                doc.set_whole_body(p, whole_body);
            }
            Some(p)
        }
        Rep::Circular => {
            let center = if wide {
                [0., -200., 0.]
            } else if matches!(stock, Stock::BossInMirror | Stock::HoleInLinear) {
                // Non-overlapping center for nested repeats (overlapping copies are measured explicitly below).
                [-5., 25., 0.]
            } else {
                [0., 0., 0.]
            };
            let p = doc.pattern(
                body,
                PatternKind::Circular {
                    axis: Axis::Z,
                    center,
                    angle: 90.,
                    count: 2,
                },
            )?;
            if doc.item(p)?.kind.whole_body() != Some(whole_body) {
                doc.set_whole_body(p, whole_body);
            }
            Some(p)
        }
        Rep::Mirror => {
            let (plane, off) = if wide {
                (Plane3::Yz, 60.)
            } else if matches!(stock, Stock::BossInMirror) {
                // Inner Mirror was XZ at 0; outer Mirror uses orthogonal YZ at 0 (same-plane coincidence measured separately).
                (Plane3::Yz, 0.)
            } else {
                (Plane3::Xz, 0.)
            };
            doc.mirror_with_mode(body, plane, off, true, whole_body)
        }
    }
}

/// What pick(s) a later row holds, plus how to locate the same geometric entity on the wrapped mesh.
#[derive(Clone)]
enum Locator {
    Face(P3, P3),
    Edge(P3),
}

struct LaterBuilt {
    /// Item that holds `pick_names`
    pick_item: ItemId,
    /// Root item to build history for
    root: ItemId,
    /// Optional plane id for reference_plane_query
    plane_id: Option<ItemId>,
    /// (slot in pick_item.pick_names, locator on the wrapped body (or on intermediate body if Derived))
    picks: Vec<(usize, Locator)>,
    /// If the pick is on an intermediate row above `body` (e.g. PlaneAboveFinish, DerivedBlendChamfer)
    query_body_after: Option<ItemId>,
    /// Whether `pick_item` actually sees `wrapper` after `wrap_body` (false for PlaneDirect on `body`!)
    sees_wrapper: bool,
}

fn locate_on_mesh(m: &Mesh, loc: &Locator) -> Option<PickName> {
    match *loc {
        Locator::Face(pt, n) => {
            let f = m.face_at(pt, n)? as usize;
            m.face_name(f).cloned()
        }
        Locator::Edge(pt) => {
            let e = m.edge_at(pt)? as usize;
            m.edge_name_at(e, pt)
        }
    }
}

fn add_later_row(
    doc: &mut Document,
    engine: &mut MeshEngine,
    g: &StockGeom,
    stock: Stock,
    tk: TargetKind,
    later: LaterRow,
) -> Option<LaterBuilt> {
    let m = build_exact(engine, doc, g.body);
    let (face_loc, edge_loc, edge2_loc, hole2_pt): (
        Option<(P3, P3)>,
        Option<P3>,
        Option<(P3, P3)>,
        Option<P3>,
    ) = match tk {
        TargetKind::RepeatedOnly => (
            Some(g.rep_face),
            Some(g.rep_edge),
            g.rep_edge2,
            Some(g.rep_face.0),
        ),
        TargetKind::RestOfBody => (
            g.rest_face,
            g.rest_edge,
            g.rest_edge.zip(g.rest_edge2),
            g.rest_face.map(|x| x.0),
        ),
        TargetKind::BetweenTwo => (
            g.rest_face,
            g.between_edge,
            g.between_edge.zip(g.between_edge2),
            g.between_hole_pt,
        ),
        TargetKind::MergedMirrorCut | TargetKind::MergedTouchingLinear => (
            g.merged_face,
            g.merged_edge,
            None,
            None,
        ),
    };

    match later {
        LaterRow::Fillet | LaterRow::Chamfer => {
            let ep = edge_loc?;
            // Skip Fillet/Chamfer on Hole/Rib between_edge if geometry doesn't support 1mm cleanly or test 0.5mm
            let size = if matches!(stock, Stock::Rib) || matches!(tk, TargetKind::BetweenTwo) {
                0.5
            } else {
                1.0
            };
            let e = m.edge_at(ep)? as usize;
            let nm = m.edge_name_at(e, ep)?;
            let id = if matches!(later, LaterRow::Fillet) {
                doc.fillet(g.body, size, vec![ep])?
            } else {
                doc.chamfer(g.body, size, vec![ep])?
            };
            doc.set_pick_names(id, vec![Some(nm)]);
            Some(LaterBuilt {
                pick_item: id,
                root: id,
                plane_id: None,
                picks: vec![(0, Locator::Edge(ep))],
                query_body_after: None,
                sees_wrapper: true,
            })
        }
        LaterRow::HoleFace => {
            if matches!(tk, TargetKind::BetweenTwo) {
                return None;
            }
            let (fp, fn_) = face_loc?;
            let at = FacePick {
                point: fp,
                normal: fn_,
            };
            let f = m.face_at(fp, fn_)? as usize;
            let n = m.face_name(f)?.clone();
            let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let id = doc.hole(g.body, 3., Some(4.), at)?;
            doc.set_pick_names(id, vec![Some(n)]);
            Some(LaterBuilt {
                pick_item: id,
                root: id,
                plane_id: None,
                picks: vec![(0, Locator::Face(fp, fn_))],
                query_body_after: None,
                sees_wrapper: true,
            })
        }
        LaterRow::HoleTwoEdges => {
            let (fp, fn_) = face_loc?;
            let (e1p, e2p) = edge2_loc?;
            let hp_pt = hole2_pt?;
            let entry = FacePick {
                point: hp_pt,
                normal: fn_,
            };
            let f = m.face_at(entry.point, entry.normal)? as usize;
            let face = m.face_name(f)?.clone();
            let hp = HolePlacement::new(
                &m,
                solid_engine::placement_matrix([0.; 3], [0.; 3]),
                entry,
                Some(&face),
            )?;
            let e1 = hp.edge_at(m.edge_at(e1p)? as usize, e1p).ok()?;
            let e2 = hp.edge_at(m.edge_at(e2p)? as usize, e2p).ok()?;
            let (at, picks) = hp.from_edges(&[e1, e2]).ok()?;
            let id = doc.hole(g.body, 3., Some(4.), at)?;
            doc.set_pick_names(id, picks);
            Some(LaterBuilt {
                pick_item: id,
                root: id,
                plane_id: None,
                picks: vec![
                    (0, Locator::Face(hp_pt, fn_)),
                    (1, Locator::Edge(e1p)),
                    (2, Locator::Edge(e2p)),
                ],
                query_body_after: None,
                sees_wrapper: true,
            })
        }
        LaterRow::SketchFaceExtrude => {
            if matches!(tk, TargetKind::BetweenTwo) {
                return None;
            }
            let (fp, fn_) = face_loc?;
            let f = m.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m.sketch_support(f)?;
            let fr = m.resolve_sketch_plane(&n, &grid, plane).ok()?;
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, g.body, n, grid, plane, (fr.position, fr.rotation))
                .ok()?;
            doc.try_sketch_add(
                sk,
                Outline::Circle {
                    center: to_local(fr, fp),
                    radius: 1.5,
                },
            )
            .ok()?;
            let (root, _) = doc.extrude_on_body(CombineMode::Union, g.body, sk, 3.).ok()?;
            Some(LaterBuilt {
                pick_item: sk,
                root,
                plane_id: None,
                picks: vec![(0, Locator::Face(fp, fn_))],
                query_body_after: None,
                sees_wrapper: true,
            })
        }
        LaterRow::SketchFollowsEdge => {
            let (fp, fn_) = face_loc?;
            let ep = edge_loc?;
            let f = m.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m.sketch_support(f)?;
            let fr = m.resolve_sketch_plane(&n, &grid, plane).ok()?;
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, g.body, n.clone(), grid, plane, (fr.position, fr.rotation))
                .ok()?;
            let edges = m.project_edges(&n, fr).ok()?;
            let target_2d = to_local(fr, ep);
            let target_edge_name = m.edge_name_at(m.edge_at(ep)? as usize, ep)?;
            let pe = edges.into_iter().find(|e| {
                e.unique && e.name.faces == target_edge_name.faces && e.name.ends == target_edge_name.ends
            })?;
            let conv = doc.convert_edges(sk, &[pe], true).ok()?[0];
            let c_pt_world = [fp[0] + 1.0, fp[1] + 1.0, fp[2]];
            doc.try_sketch_add(
                sk,
                Outline::Circle {
                    center: to_local(fr, c_pt_world),
                    radius: 1.5,
                },
            )
            .ok()?;
            let c_pt = doc
                .sketch_geometry(sk)?
                .curves
                .iter()
                .find_map(|r| r.1.center())?;
            doc.sketch_constrain(sk, Constraint::DistanceToLine(c_pt, conv, 5.))
                .ok()?;
            let (root, _) = doc.extrude_on_body(CombineMode::Union, g.body, sk, 3.).ok()?;
            Some(LaterBuilt {
                pick_item: sk,
                root,
                plane_id: None,
                picks: vec![(0, Locator::Face(fp, fn_)), (1, Locator::Edge(ep))],
                query_body_after: None,
                sees_wrapper: true,
            })
        }
        LaterRow::ShellOpen => {
            if matches!(tk, TargetKind::BetweenTwo)
                || matches!(stock, Stock::Pocket | Stock::Hole | Stock::Rib)
            {
                return None;
            }
            let (fp, fn_) = face_loc?;
            if matches!(tk, TargetKind::RestOfBody) {
                return None; // plate top is not outermost when boss sits on it
            }
            let at = FacePick {
                point: fp,
                normal: fn_,
            };
            let f = m.face_at(fp, fn_)? as usize;
            let n = m.face_name(f)?.clone();
            let id = doc.shell(g.body, 1.0, Some(at))?;
            doc.set_pick_names(id, vec![Some(n)]);
            Some(LaterBuilt {
                pick_item: id,
                root: id,
                plane_id: None,
                picks: vec![(0, Locator::Face(fp, fn_))],
                query_body_after: None,
                sees_wrapper: true,
            })
        }
        LaterRow::UpToFace => {
            if matches!(tk, TargetKind::BetweenTwo) {
                return None;
            }
            let (fp, fn_) = face_loc?;
            let f = m.face_at(fp, fn_)? as usize;
            let n = m.face_name(f)?.clone();
            let sk = doc
                .add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3])?;
            doc.try_sketch_add(
                sk,
                Outline::Circle {
                    center: [fp[0], fp[1]],
                    radius: 1.5,
                },
            )
            .ok()?;
            let (cut, _) = doc.extrude_on_body(CombineMode::Cut, g.body, sk, 5.).ok()?;
            doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n))
                .ok()?;
            Some(LaterBuilt {
                pick_item: cut,
                root: cut,
                plane_id: None,
                picks: vec![(0, Locator::Face(fp, fn_))],
                query_body_after: None,
                sees_wrapper: true,
            })
        }
        LaterRow::PlaneDirect => {
            if matches!(tk, TargetKind::BetweenTwo) {
                return None;
            }
            let (fp, fn_) = face_loc?;
            let f = m.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m.sketch_support(f)?;
            let pid = doc.add_reference_plane(
                ReferencePlane {
                    support: PlaneSupport::Face(PlaneFace {
                        target: g.body,
                        grid,
                        plane,
                    }),
                    offset: 5.,
                },
                vec![n],
            ).ok()?;
            let sk = doc.add_sketch_on_plane(pid)?;
            doc.try_sketch_add(
                sk,
                Outline::Circle {
                    center: [0., 0.],
                    radius: 2.,
                },
            )
            .ok()?;
            let ext = doc.extrude(sk, 3.)?;
            Some(LaterBuilt {
                pick_item: pid,
                root: ext,
                plane_id: Some(pid),
                picks: vec![(0, Locator::Face(fp, fn_))],
                query_body_after: None,
                // NOTE: PlaneDirect has target == g.body, which wrap_body does NOT rewrite!
                sees_wrapper: false,
            })
        }
        LaterRow::PlaneAboveFinish => {
            if matches!(tk, TargetKind::BetweenTwo) {
                return None;
            }
            let (fp, fn_) = face_loc?;
            // Put a harmless Chamfer on an unrelated edge first so Plane stands on an ancestor of `body`.
            let far_edge = g.rest_edge.unwrap_or([-28., -15., 20.]);
            let fe = m.edge_at(far_edge)? as usize;
            let fnm = m.edge_name_at(fe, far_edge)?;
            let ch = doc.chamfer(g.body, 0.5, vec![far_edge])?;
            doc.set_pick_names(ch, vec![Some(fnm)]);
            let m2 = build_exact(engine, doc, ch);
            let f = m2.face_at(fp, fn_)? as usize;
            let (n, grid, plane) = m2.sketch_support(f)?;
            let pid = doc.add_reference_plane(
                ReferencePlane {
                    support: PlaneSupport::Face(PlaneFace {
                        target: ch,
                        grid,
                        plane,
                    }),
                    offset: 5.,
                },
                vec![n],
            ).ok()?;
            let sk = doc.add_sketch_on_plane(pid)?;
            doc.try_sketch_add(
                sk,
                Outline::Circle {
                    center: [0., 0.],
                    radius: 2.,
                },
            )
            .ok()?;
            let ext = doc.extrude(sk, 3.)?;
            Some(LaterBuilt {
                pick_item: pid,
                root: ext,
                plane_id: Some(pid),
                picks: vec![(0, Locator::Face(fp, fn_))],
                query_body_after: Some(ch),
                sees_wrapper: true,
            })
        }
        LaterRow::DerivedBlendChamfer => {
            // Only for RepeatedOnly on Boss/WholeBody/BossInLinear: Fillet an edge, then Chamfer
            // an edge of the Fillet's blend face! Tests nested `parents` inside `blend`!
            if !matches!(tk, TargetKind::RepeatedOnly)
                || !matches!(stock, Stock::Boss | Stock::WholeBody | Stock::BossInLinear)
            {
                return None;
            }
            let ep = edge_loc?;
            let e = m.edge_at(ep)? as usize;
            let nm = m.edge_name_at(e, ep)?;
            let fil = doc.fillet(g.body, 2.0, vec![ep])?;
            doc.set_pick_names(fil, vec![Some(nm)]);
            let m2 = build_exact(engine, doc, fil);
            // Find the edge between the blend face and the top face: shifted -2 in x from ep.
            let blend_edge_pt = [ep[0] - 2.0, ep[1], ep[2]];
            let be = m2.edge_at(blend_edge_pt)? as usize;
            let bnm = m2.edge_name_at(be, blend_edge_pt)?;
            let ch = doc.chamfer(fil, 0.5, vec![blend_edge_pt])?;
            doc.set_pick_names(ch, vec![Some(bnm)]);
            Some(LaterBuilt {
                pick_item: ch,
                root: ch,
                plane_id: None,
                picks: vec![(0, Locator::Edge(blend_edge_pt))],
                query_body_after: Some(fil),
                sees_wrapper: true,
            })
        }
    }
}

#[test]
fn probe_part_a_and_b() {
    let mut engine = MeshEngine::new();
    let mut rows_a = vec![
        "stock\ttarget_kind\tlater_row\trepeat\twhole_body\tslot\tsees_wrapper\tbefore_ok\traw_after_ok\tpred_eq_engine\tpred_builds\tundo_ok\tredo_ok\treopen_ok\tremove_alone_ok\tsaved_before\tpredicted\tengine_after\tnote".to_string(),
    ];

    let mut total_cells = 0usize;
    let mut eq_cells = 0usize;
    let mut mismatch_lines = vec![];
    let mut sees_false_count = 0usize;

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
        LaterRow::DerivedBlendChamfer,
    ];
    let reps = [Rep::Linear1D, Rep::Linear2D, Rep::Circular, Rep::Mirror];

    // 1. Standard non-merged matrix
    for stock in stocks {
        for tk in [
            TargetKind::RepeatedOnly,
            TargetKind::RestOfBody,
            TargetKind::BetweenTwo,
        ] {
            for later in later_rows {
                for rep in reps {
                    for whole_body in [false, true] {
                        // Filter invalid stock/mode combos quickly
                        if !whole_body
                            && matches!(stock, Stock::WholeBody | Stock::WholeInLinear)
                        {
                            continue;
                        }
                        // To keep table focused and fast while covering every axis completely:
                        // For Boss & WholeBody run all 4 repeats x both modes x all later rows.
                        // For Pocket, Hole, Rib, nested stocks: run Linear1D & Mirror x both modes x all later rows,
                        // plus Linear2D & Circular on Chamfer/HoleFace/SketchFaceExtrude/UpToFace.
                        let full_axis = matches!(stock, Stock::Boss | Stock::WholeBody);
                        if !full_axis
                            && matches!(rep, Rep::Linear2D | Rep::Circular)
                            && !matches!(
                                later,
                                LaterRow::Chamfer
                                    | LaterRow::HoleFace
                                    | LaterRow::SketchFaceExtrude
                                    | LaterRow::UpToFace
                                    | LaterRow::SketchFollowsEdge
                            )
                        {
                            continue;
                        }
                        // Skip redundant WholeInLinear x RestOfBody/BetweenTwo
                        if matches!(stock, Stock::WholeBody | Stock::WholeInLinear)
                            && !matches!(tk, TargetKind::RepeatedOnly)
                        {
                            continue;
                        }

                        let mut doc = Document::new();
                        let g = make_stock(&mut doc, &mut engine, stock);
                        if !whole_body && !g.can_feature_repeat {
                            continue;
                        }
                        let Some(lb) = add_later_row(&mut doc, &mut engine, &g, stock, tk, later)
                        else {
                            continue;
                        };
                        let hb_before = doc.build_history(lb.root, &mut engine, &|| false).unwrap();
                        let before_ok = hb_before.rows.values().all(|r| r.failure.is_none());
                        if !before_ok {
                            continue;
                        }
                        let vol_before = hb_before.rows[&lb.root]
                            .mesh
                            .as_ref()
                            .map(|m| m.volume)
                            .unwrap_or(0.0);

                        let saved_before: Vec<(usize, PickName)> = lb
                            .picks
                            .iter()
                            .map(|(slot, _)| {
                                (
                                    *slot,
                                    doc.item(lb.pick_item).unwrap().pick_names[*slot]
                                        .clone()
                                        .unwrap(),
                                )
                            })
                            .collect();

                        // Insert repeat via wrap_body just like app/src/patterns.rs:1038
                        let wide = whole_body
                            && !matches!(stock, Stock::WholeBody | Stock::WholeInLinear);
                        let parent_pose = doc.world_in_parent(g.body);
                        let world = {
                            let item = doc.item(g.body).unwrap();
                            (item.position, item.rotation)
                        };
                        let rev_before = doc.revision();
                        let Some(wrapper) = doc.wrap_body(g.body, |d| {
                            if parent_pose.is_some() {
                                d.set_position(g.body, world.0);
                                d.set_rotation(g.body, world.1);
                            }
                            let id = create_repeat(d, g.body, rep, whole_body, wide, None, stock)?;
                            if let Some((p, r)) = parent_pose {
                                d.set_position(id, p);
                                d.set_rotation(id, r);
                            }
                            Some(id)
                        }) else {
                            continue;
                        };

                        // Build the raw body AFTER insert (without modifying picks)
                        let hb_raw = doc.build_history(lb.root, &mut engine, &|| false).unwrap();
                        let raw_after_ok = hb_raw.rows.values().all(|r| r.failure.is_none());

                        // Compute predicted picks using our document-only rule
                        let repeated = repeated_items_for(&doc, g.body, whole_body);

                        // Apply the rule to ALL ancestors above wrapper (needed if DerivedBlendChamfer or PlaneAboveFinish)
                        let mut doc_pred = Document::from_json(&doc.to_json()).unwrap();
                        if lb.sees_wrapper {
                            // Also update intermediate row if DerivedBlendChamfer / PlaneAboveFinish!
                            let mut to_update = vec![lb.pick_item];
                            if let Some(inter) = lb.query_body_after {
                                to_update.push(inter);
                            }
                            for item_id in to_update {
                                let new_picks: Vec<Option<PickName>> = doc_pred
                                    .item(item_id)
                                    .unwrap()
                                    .pick_names
                                    .iter()
                                    .map(|p| {
                                        p.as_ref().map(|n| apply_rule(n, wrapper, &repeated))
                                    })
                                    .collect();
                                doc_pred.set_pick_names(item_id, new_picks);
                            }
                        }

                        // Build the target body that `lb.pick_item` queries on `doc_pred`
                        let query_id = lb.query_body_after.unwrap_or(if lb.sees_wrapper {
                            wrapper
                        } else {
                            g.body
                        });
                        let query_mesh = match doc_pred.tagged_solid_of(query_id) {
                            Some(s) => engine.build_within(&s, CPU).ok(),
                            None => None,
                        };

                        let hb_pred =
                            doc_pred.build_history(lb.root, &mut engine, &|| false).unwrap();
                        let pred_builds = hb_pred.rows.values().all(|r| r.failure.is_none())
                            && lb.plane_id.map_or(true, |pid| {
                                doc_pred
                                    .reference_plane_query(pid)
                                    .and_then(|q| engine.build_within(&q, CPU).ok())
                                    .is_some_and(|m| m.sketch_error.is_none())
                            });

                        // Part B checks: Undo, Redo, Reopen, Remove-alone
                        // Test Undo/Redo directly on `doc` (single undo step!)
                        assert!(doc.revision() > rev_before);
                        let undo_ok = doc.undo()
                            && doc.item(wrapper).is_none()
                            && doc
                                .build_history(lb.root, &mut engine, &|| false)
                                .unwrap()
                                .rows
                                .get(&lb.root)
                                .and_then(|r| r.mesh.as_ref())
                                .is_some_and(|m| (m.volume - vol_before).abs() < 1e-2);
                        let redo_ok = doc.redo() && doc.item(wrapper).is_some();

                        let reopen_ok = {
                            let re = Document::from_json(&doc_pred.to_json()).unwrap();
                            re.build_history(lb.root, &mut engine, &|| false)
                                .unwrap()
                                .rows
                                .values()
                                .all(|r| r.failure.is_none())
                        };

                        let remove_alone_ok = {
                            let mut dr = Document::from_json(&doc_pred.to_json()).unwrap();
                            let plan = dr.delete_plan(&[wrapper], &HashSet::new()).unwrap();
                            let asks = plan.asks();
                            let deleted = dr.delete_unasked(&[wrapper], &HashSet::new()).is_ok();
                            let rebuilt = deleted
                                && dr
                                    .build_history(lb.root, &mut engine, &|| false)
                                    .unwrap()
                                    .rows
                                    .get(&lb.root)
                                    .and_then(|r| r.mesh.as_ref())
                                    .is_some_and(|m| (m.volume - vol_before).abs() < 1e-2);
                            !asks && rebuilt
                        };

                        for ((slot, before_pick), (_, loc)) in
                            saved_before.iter().zip(lb.picks.iter())
                        {
                            let predicted = if lb.sees_wrapper {
                                apply_rule(before_pick, wrapper, &repeated)
                            } else {
                                before_pick.clone()
                            };
                            let engine_pick = query_mesh
                                .as_ref()
                                .and_then(|qm| locate_on_mesh(qm, loc));
                            let eq = engine_pick
                                .as_ref()
                                .is_some_and(|ep| same_pick_structure(&predicted, ep));

                            total_cells += 1;
                            if !lb.sees_wrapper {
                                sees_false_count += 1;
                            }
                            if eq {
                                eq_cells += 1;
                            } else {
                                mismatch_lines.push(format!(
                                    "{stock:?}/{tk:?}/{later:?}/{rep:?}/whole={whole_body}/slot={slot} sees={}: pred={} vs eng={} (pred_builds={pred_builds})",
                                    lb.sees_wrapper,
                                    fmt_pick(&predicted),
                                    engine_pick.as_ref().map_or("<NONE>".into(), fmt_pick),
                                ));
                            }
                            rows_a.push(format!(
                                "{stock:?}\t{tk:?}\t{later:?}\t{rep:?}\t{whole_body}\t{slot}\t{}\t{before_ok}\t{raw_after_ok}\t{eq}\t{pred_builds}\t{undo_ok}\t{redo_ok}\t{reopen_ok}\t{remove_alone_ok}\t{}\t{}\t{}\t",
                                lb.sees_wrapper,
                                fmt_pick(before_pick),
                                fmt_pick(&predicted),
                                engine_pick.as_ref().map_or("<NONE>".into(), fmt_pick),
                            ));
                        }
                    }
                }
            }
        }
    }

    // 2. Merged-by-copies matrix (Finding 3: Mirror cutting boss at x=-17 & touching Linear x=+10)
    for stock in [Stock::Boss, Stock::WholeBody] {
        for merged_tk in [TargetKind::MergedMirrorCut, TargetKind::MergedTouchingLinear] {
            let rep = match merged_tk {
                TargetKind::MergedMirrorCut => Rep::Mirror,
                TargetKind::MergedTouchingLinear => Rep::Linear1D,
                _ => unreachable!(),
            };
            for whole_body in [false, true] {
                if !whole_body && matches!(stock, Stock::WholeBody) {
                    continue;
                }
                for later in [
                    LaterRow::Chamfer,
                    LaterRow::Fillet,
                    LaterRow::HoleFace,
                    LaterRow::SketchFaceExtrude,
                    LaterRow::ShellOpen,
                    LaterRow::UpToFace,
                    LaterRow::PlaneAboveFinish,
                ] {
                    let mut doc = Document::new();
                    let g = make_stock(&mut doc, &mut engine, stock);
                    let Some(lb) = add_later_row(&mut doc, &mut engine, &g, stock, merged_tk, later)
                    else {
                        continue;
                    };
                    let hb_before = doc.build_history(lb.root, &mut engine, &|| false).unwrap();
                    if !hb_before.rows.values().all(|r| r.failure.is_none()) {
                        continue;
                    }
                    let saved_before: Vec<(usize, PickName)> = lb
                        .picks
                        .iter()
                        .map(|(slot, _)| {
                            (
                                *slot,
                                doc.item(lb.pick_item).unwrap().pick_names[*slot]
                                    .clone()
                                    .unwrap(),
                            )
                        })
                        .collect();
                    let Some(wrapper) = doc.wrap_body(g.body, |d| {
                        create_repeat(d, g.body, rep, whole_body, false, Some(merged_tk), stock)
                    }) else {
                        continue;
                    };
                    let hb_raw = doc.build_history(lb.root, &mut engine, &|| false).unwrap();
                    let raw_after_ok = hb_raw.rows.values().all(|r| r.failure.is_none());
                    let repeated = repeated_items_for(&doc, g.body, whole_body);

                    let mut doc_pred = Document::from_json(&doc.to_json()).unwrap();
                    let mut to_update = vec![lb.pick_item];
                    if let Some(inter) = lb.query_body_after {
                        to_update.push(inter);
                    }
                    for item_id in to_update {
                        let new_picks: Vec<Option<PickName>> = doc_pred
                            .item(item_id)
                            .unwrap()
                            .pick_names
                            .iter()
                            .map(|p| p.as_ref().map(|n| apply_rule(n, wrapper, &repeated)))
                            .collect();
                        doc_pred.set_pick_names(item_id, new_picks);
                    }
                    let query_id = lb.query_body_after.unwrap_or(wrapper);
                    let query_mesh = doc_pred
                        .tagged_solid_of(query_id)
                        .and_then(|s| engine.build_within(&s, CPU).ok());
                    let hb_pred =
                        doc_pred.build_history(lb.root, &mut engine, &|| false).unwrap();
                    let pred_builds = hb_pred.rows.values().all(|r| r.failure.is_none());

                    for ((slot, before_pick), (_, loc)) in
                        saved_before.iter().zip(lb.picks.iter())
                    {
                        let predicted = apply_rule(before_pick, wrapper, &repeated);
                        let engine_pick = query_mesh
                            .as_ref()
                            .and_then(|qm| locate_on_mesh(qm, loc));
                        let eq = engine_pick
                            .as_ref()
                            .is_some_and(|ep| same_pick_structure(&predicted, ep));

                        total_cells += 1;
                        if eq {
                            eq_cells += 1;
                        } else {
                            mismatch_lines.push(format!(
                                "{stock:?}/{merged_tk:?}/{later:?}/{rep:?}/whole={whole_body}/slot={slot}: raw_ok={raw_after_ok} pred_builds={pred_builds} | pred={} vs eng={}",
                                fmt_pick(&predicted),
                                engine_pick.as_ref().map_or("<NONE>".into(), fmt_pick),
                            ));
                        }
                        rows_a.push(format!(
                            "{stock:?}\t{merged_tk:?}\t{later:?}\t{rep:?}\t{whole_body}\t{slot}\ttrue\ttrue\t{raw_after_ok}\t{eq}\t{pred_builds}\t-\t-\t-\t-\t{}\t{}\t{}\tmerged",
                            fmt_pick(before_pick),
                            fmt_pick(&predicted),
                            engine_pick.as_ref().map_or("<NONE>".into(), fmt_pick),
                        ));
                    }
                }
            }
        }
    }

    std::fs::write(format!("{OUT_DIR}/table_a.tsv"), rows_a.join("\n") + "\n").unwrap();
    println!("PART A SUMMARY: total_pick_cells={total_cells}, exact_rule_eq_engine={eq_cells}, mismatches={}, sees_wrapper_false={sees_false_count}", mismatch_lines.len());
    for line in &mismatch_lines {
        println!("MISMATCH: {line}");
    }
}

#[test]
fn probe_part_a_special_cases() {
    let mut engine = MeshEngine::new();
    let mut rows = vec![
        "case\twhole_body\tslot\tsees_wrapper\traw_after_ok\tpred_eq_engine\tpred_builds\tsaved_before\tpredicted\tengine_after\tnote".to_string(),
    ];

    // 1. Half-merged edge: Boss + Mirror YZ at x=-17, Chamfer on orig_far [-25, -15, 20] (side NOT merged, top IS merged!)
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let g = make_stock(&mut doc, &mut engine, Stock::Boss);
        let m = build_exact(&mut engine, &doc, g.body);
        let ep = [-25., -15., 20.];
        let nm = m.edge_name_at(m.edge_at(ep).unwrap() as usize, ep).unwrap();
        let ch = doc.chamfer(g.body, 1.0, vec![ep]).unwrap();
        doc.set_pick_names(ch, vec![Some(nm.clone())]);
        let wrapper = doc.wrap_body(g.body, |d| d.mirror_with_mode(g.body, Plane3::Yz, -17., true, whole_body)).unwrap();
        let raw_ok = doc.build_history(ch, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let repeated = repeated_items_for(&doc, g.body, whole_body);
        let pred = apply_rule(&nm, wrapper, &repeated);
        let mut dp = Document::from_json(&doc.to_json()).unwrap();
        dp.set_pick_names(ch, vec![Some(pred.clone())]);
        let pred_builds = dp.build_history(ch, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let wm = build_exact(&mut engine, &doc, wrapper);
        let eng = locate_on_mesh(&wm, &Locator::Edge(ep));
        let eq = eng.as_ref().is_some_and(|e| same_pick_structure(&pred, e));
        rows.push(format!(
            "half_merged_mirror_orig_far\t{whole_body}\t0\ttrue\t{raw_ok}\t{eq}\t{pred_builds}\t{}\t{}\t{}\tside keeps instance 0, merged top loses instance 0 via common_surface",
            fmt_pick(&nm), fmt_pick(&pred), eng.as_ref().map_or("<NONE>".into(), fmt_pick)
        ));
    }

    // 2. Overlapping holes triggering parallel::cut (Hole d=10 + Linear1D spacing=6 -> floor loses instance 0, gains ends=[wall])
    for (label, stock, rep_fn) in [
        ("overlapping_hole_linear_s6", Stock::Hole, true),
        ("overlapping_hole_in_linear_circular", Stock::HoleInLinear, false),
    ] {
        for later_face in [true, false] {
            let mut doc = Document::new();
            let g = make_stock(&mut doc, &mut engine, stock);
            let m = build_exact(&mut engine, &doc, g.body);
            let (item_id, before_nm, loc) = if later_face {
                let at = FacePick { point: g.rep_face.0, normal: g.rep_face.1 };
                let f = m.face_at(at.point, at.normal).unwrap() as usize;
                let n = m.face_name(f).unwrap().clone();
                let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
                let h = doc.hole(g.body, 3., Some(4.), at).unwrap();
                doc.set_pick_names(h, vec![Some(n.clone())]);
                (h, n, Locator::Face(g.rep_face.0, g.rep_face.1))
            } else {
                let ep = g.rep_edge;
                let n = m.edge_name_at(m.edge_at(ep).unwrap() as usize, ep).unwrap();
                let ch = doc.chamfer(g.body, 1.0, vec![ep]).unwrap();
                doc.set_pick_names(ch, vec![Some(n.clone())]);
                (ch, n, Locator::Edge(ep))
            };
            let wrapper = doc.wrap_body(g.body, |d| {
                if rep_fn {
                    let p = d.pattern(g.body, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 })?;
                    d.set_whole_body(p, false);
                    Some(p)
                } else {
                    let p = d.pattern(g.body, PatternKind::Circular { axis: Axis::Z, center: [0., 0., 0.], angle: 90., count: 2 })?;
                    d.set_whole_body(p, false);
                    Some(p)
                }
            }).unwrap();
            let raw_ok = doc.build_history(item_id, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
            let repeated = repeated_items_for(&doc, g.body, false);
            let pred = apply_rule(&before_nm, wrapper, &repeated);
            let mut dp = Document::from_json(&doc.to_json()).unwrap();
            dp.set_pick_names(item_id, vec![Some(pred.clone())]);
            let pred_builds = dp.build_history(item_id, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
            let wm = build_exact(&mut engine, &doc, wrapper);
            let eng = locate_on_mesh(&wm, &loc);
            let eq = eng.as_ref().is_some_and(|e| same_pick_structure(&pred, e));
            let kind_lbl = if later_face { "HoleFace" } else { "Chamfer_floor_wall" };
            rows.push(format!(
                "{label}/{kind_lbl}\tfalse\t0\ttrue\t{raw_ok}\t{eq}\t{pred_builds}\t{}\t{}\t{}\tparallel::cut merges all hole floors into single Extrude cap",
                fmt_pick(&before_nm), fmt_pick(&pred), eng.as_ref().map_or("<NONE>".into(), fmt_pick)
            ));
        }
    }

    // 3. Coincident copies: Mirror YZ at x=-20 on boss centered at (-20,-15) (exact self-reflection!)
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let g = make_stock(&mut doc, &mut engine, Stock::Boss);
        let m = build_exact(&mut engine, &doc, g.body);
        let ep = g.rep_edge;
        let nm = m.edge_name_at(m.edge_at(ep).unwrap() as usize, ep).unwrap();
        let ch = doc.chamfer(g.body, 1.0, vec![ep]).unwrap();
        doc.set_pick_names(ch, vec![Some(nm.clone())]);
        let wrapper = doc.wrap_body(g.body, |d| d.mirror_with_mode(g.body, Plane3::Yz, -20., true, whole_body)).unwrap();
        let raw_ok = doc.build_history(ch, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let repeated = repeated_items_for(&doc, g.body, whole_body);
        let pred = apply_rule(&nm, wrapper, &repeated);
        let mut dp = Document::from_json(&doc.to_json()).unwrap();
        dp.set_pick_names(ch, vec![Some(pred.clone())]);
        let pred_builds = dp.build_history(ch, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let wm = build_exact(&mut engine, &doc, wrapper);
        let eng = locate_on_mesh(&wm, &Locator::Edge(ep));
        let eq = eng.as_ref().is_some_and(|e| same_pick_structure(&pred, e));
        rows.push(format!(
            "self_coincident_mirror_x_neg20\t{whole_body}\t0\ttrue\t{raw_ok}\t{eq}\t{pred_builds}\t{}\t{}\t{}\tcopy coincides with original",
            fmt_pick(&nm), fmt_pick(&pred), eng.as_ref().map_or("<NONE>".into(), fmt_pick)
        ));
    }

    // 4. Mirror with keep=false (no original kept -> instance 1 only, original is gone!)
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let g = make_stock(&mut doc, &mut engine, Stock::Boss);
        let m = build_exact(&mut engine, &doc, g.body);
        let ep = g.rep_edge;
        let nm = m.edge_name_at(m.edge_at(ep).unwrap() as usize, ep).unwrap();
        let ch = doc.chamfer(g.body, 1.0, vec![ep]).unwrap();
        doc.set_pick_names(ch, vec![Some(nm.clone())]);
        let wrapper = doc.wrap_body(g.body, |d| d.mirror_with_mode(g.body, Plane3::Xz, 0., false, whole_body)).unwrap();
        let raw_ok = doc.build_history(ch, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let repeated = repeated_items_for(&doc, g.body, whole_body);
        let pred = apply_rule(&nm, wrapper, &repeated);
        let wm = build_exact(&mut engine, &doc, wrapper);
        let eng = locate_on_mesh(&wm, &Locator::Edge(ep));
        rows.push(format!(
            "mirror_keep_false\t{whole_body}\t0\ttrue\t{raw_ok}\tfalse\tfalse\t{}\t{}\t{}\tkeep=false removes original entirely; instance 0 does not exist",
            fmt_pick(&nm), fmt_pick(&pred), eng.as_ref().map_or("<NONE>".into(), fmt_pick)
        ));
    }

    // 5. Free-plane sketch converting an edge of `body` directly vs converting an edge of ancestor `ch`
    for on_ancestor in [false, true] {
        let mut doc = Document::new();
        let g = make_stock(&mut doc, &mut engine, Stock::Boss);
        let target_body = if on_ancestor {
            let m0 = build_exact(&mut engine, &doc, g.body);
            let fe = [50., 0., 10.];
            let fnm = m0.edge_name_at(m0.edge_at(fe).unwrap() as usize, fe).unwrap();
            let ch = doc.chamfer(g.body, 0.5, vec![fe]).unwrap();
            doc.set_pick_names(ch, vec![Some(fnm)]);
            ch
        } else {
            g.body
        };
        let m = build_exact(&mut engine, &doc, target_body);
        let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        let fr = solid_engine::SketchFrame { plane: Plane::Xy, position: [0., 0., 20.], rotation: [0.; 3] };
        let edges = m.project_part_edges(target_body, fr).unwrap();
        let ep = g.rep_edge;
        let enm = m.edge_name_at(m.edge_at(ep).unwrap() as usize, ep).unwrap();
        let pe = edges.into_iter().find(|e| e.unique && e.name.faces == enm.faces).unwrap();
        doc.convert_edges(sk, &[pe], true).unwrap();
        let before_nm = doc.item(sk).unwrap().pick_names[1].clone().unwrap();
        let wrapper = doc.wrap_body(g.body, |d| {
            let p = d.pattern(g.body, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 })?;
            d.set_whole_body(p, false);
            Some(p)
        }).unwrap();
        // Check whether sketch's projected_sources points to target_body (for !on_ancestor, target_body==g.body, NOT wrapper!)
        let sk_ref_ok = doc.build_history(sk, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let repeated = repeated_items_for(&doc, g.body, false);
        let pred = if on_ancestor { apply_rule(&before_nm, wrapper, &repeated) } else { before_nm.clone() };
        let qm = build_exact(&mut engine, &doc, target_body);
        let eng = locate_on_mesh(&qm, &Locator::Edge(ep));
        let eq = eng.as_ref().is_some_and(|e| same_pick_structure(&pred, e));
        rows.push(format!(
            "free_plane_sketch_on_ancestor={on_ancestor}\tfalse\t1\t{on_ancestor}\t{sk_ref_ok}\t{eq}\ttrue\t{}\t{}\t{}\tfree-plane ProjectedEdge uses same_original_surfaces too",
            fmt_pick(&before_nm), fmt_pick(&pred), eng.as_ref().map_or("<NONE>".into(), fmt_pick)
        ));
    }

    // 6. Split plate edge whose `ends` include a repeated boss side (boss placed flush at plate edge x=-50!)
    for whole_body in [false, true] {
        let mut doc = Document::new();
        let plate = make_plate(&mut doc, 10.);
        let m0 = build_exact(&mut engine, &doc, plate);
        let top = m0.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m0.sketch_support(top).unwrap();
        let fr = m0.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        // Boss flush with plate x=-50 edge, y in [-5..5], x in [-50..-40] -> splits plate's x=-50 top edge into TWO pieces!
        doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [-45., 0., 10.]), size: [10., 10.] }).unwrap();
        let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
        let m = build_exact(&mut engine, &doc, boss);
        let ep = [-50., -25., 10.]; // lower piece of plate's x=-50 top edge, bounded at y=-5 by boss side!
        let nm = m.edge_name_at(m.edge_at(ep).unwrap() as usize, ep).unwrap();
        let ch = doc.chamfer(boss, 1.0, vec![ep]).unwrap();
        doc.set_pick_names(ch, vec![Some(nm.clone())]);
        let wrapper = doc.wrap_body(boss, |d| {
            let p = d.pattern(boss, PatternKind::Linear { axis: Axis::Y, spacing: 30., count: 2 })?;
            d.set_whole_body(p, whole_body);
            Some(p)
        }).unwrap();
        let raw_ok = doc.build_history(ch, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let repeated = repeated_items_for(&doc, boss, whole_body);
        let pred = apply_rule(&nm, wrapper, &repeated);
        let mut dp = Document::from_json(&doc.to_json()).unwrap();
        dp.set_pick_names(ch, vec![Some(pred.clone())]);
        let pred_builds = dp.build_history(ch, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        let wm = build_exact(&mut engine, &doc, wrapper);
        let eng = locate_on_mesh(&wm, &Locator::Edge(ep));
        let eq = eng.as_ref().is_some_and(|e| same_pick_structure(&pred, e));
        rows.push(format!(
            "split_plate_edge_with_boss_end\t{whole_body}\t0\ttrue\t{raw_ok}\t{eq}\t{pred_builds}\t{}\t{}\t{}\tboss splits plate edge so pick.ends holds boss face",
            fmt_pick(&nm), fmt_pick(&pred), eng.as_ref().map_or("<NONE>".into(), fmt_pick)
        ));
    }

    // 7. Hole at sketch points on `body` (sketch attached to `body`, parent of `body` is Kind::Hole!)
    {
        let mut doc = Document::new();
        let g = make_stock(&mut doc, &mut engine, Stock::Boss);
        let m = build_exact(&mut engine, &doc, g.body);
        let f = m.face_at(g.rep_face.0, g.rep_face.1).unwrap() as usize;
        let (n, grid, plane) = m.sketch_support(f).unwrap();
        let fr = m.resolve_sketch_plane(&n, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, g.body, n, grid, plane, (fr.position, fr.rotation)).unwrap();
        doc.sketch_add_point(sk, to_local(fr, g.rep_face.0), &[]).unwrap();
        let h = doc.hole_at_sketch_points(g.body, sk, Default::default(), 3., Some(4.)).unwrap();
        let before_nm = doc.item(sk).unwrap().pick_names[0].clone().unwrap();
        let wrapper = doc.wrap_body(g.body, |d| {
            let p = d.pattern(g.body, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 })?;
            d.set_whole_body(p, false);
            Some(p)
        }).unwrap();
        let sk_target_after = doc.sketch_attachment(sk).unwrap().target;
        let raw_ok = doc.build_history(h, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        rows.push(format!(
            "sketch_hole_on_body\tfalse\t0\t{}\t{raw_ok}\ttrue\t{raw_ok}\t{}\t{}\t-\tsketch attachment target after wrap_body = {sk_target_after} (body={}, wrapper={wrapper})",
            sk_target_after == wrapper, fmt_pick(&before_nm), fmt_pick(&before_nm), g.body
        ));
    }

    // 8. Standalone attached sketch on `body` (not extruded yet)
    {
        let mut doc = Document::new();
        let g = make_stock(&mut doc, &mut engine, Stock::Boss);
        let m = build_exact(&mut engine, &doc, g.body);
        let f = m.face_at(g.rep_face.0, g.rep_face.1).unwrap() as usize;
        let (n, grid, plane) = m.sketch_support(f).unwrap();
        let fr = m.resolve_sketch_plane(&n, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, g.body, n, grid, plane, (fr.position, fr.rotation)).unwrap();
        let before_nm = doc.item(sk).unwrap().pick_names[0].clone().unwrap();
        let wrapper = doc.wrap_body(g.body, |d| {
            let p = d.pattern(g.body, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 })?;
            d.set_whole_body(p, false);
            Some(p)
        }).unwrap();
        let sk_target_after = doc.sketch_attachment(sk).unwrap().target;
        let raw_ok = doc.build_history(sk, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
        rows.push(format!(
            "standalone_sketch_on_body\tfalse\t0\t{}\t{raw_ok}\ttrue\t{raw_ok}\t{}\t{}\t-\tsketch attachment target after wrap_body = {sk_target_after} (body={}, wrapper={wrapper})",
            sk_target_after == wrapper, fmt_pick(&before_nm), fmt_pick(&before_nm), g.body
        ));
    }

    std::fs::write(format!("{OUT_DIR}/table_a_special.tsv"), rows.join("\n") + "\n").unwrap();
    for r in &rows {
        println!("{r}");
    }
}
