//! Decision N-448 (`removealone1`): a pick on the original of a Pattern or Mirror stays
//! the original's when its repeat is not in the body, and Delete does not ask about it.
//!
//! Every volume below is a hand figure written from elementary geometry (never computed from
//! the tested build), and every cell checks that the later feature remains at its exact
//! geometric place, that Delete asks nothing, and that Undo, Redo, and Save+Reopen hold.
#[path = "removealone1/main_fixtures.rs"]
mod main_fixtures;

use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane,
    Plane3, ProjectedCurve, RepeatReference, RepeatReferenceKind, Segment, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind,
    PlaneFace, PlaneSupport, ReferencePlane, ShapeKind,
};
use std::collections::HashSet;
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Original {
    Boss,
    Pocket,
    Hole,
    WholeBody,
    BossWhole,
    Rib,
}

impl Original {
    const CORE: [Self; 4] = [Self::Boss, Self::Pocket, Self::Hole, Self::WholeBody];
    const ALL: [Self; 6] = [
        Self::Boss,
        Self::Pocket,
        Self::Hole,
        Self::WholeBody,
        Self::BossWhole,
        Self::Rib,
    ];
    fn whole_body(self) -> bool {
        matches!(self, Self::WholeBody | Self::BossWhole)
    }
    /// Exact hand volume of the single original body (without any repeat copies).
    fn single_volume(self) -> f64 {
        match self {
            // 100x100x10 plate + 10x10x10 boss
            Self::Boss | Self::BossWhole => 100_000. + 1_000.,
            // 100x100x20 plate - 10x10x8 pocket
            Self::Pocket => 200_000. - 800.,
            // 100x100x20 plate - pi * 5^2 * 8 blind hole
            Self::Hole => 200_000. - 200. * PI,
            // 16x16x20 extruded prism
            Self::WholeBody => 5_120.,
            // 100x100x10 plate + tent rib (0.5 * 12 * 6 * 2 = 72)
            Self::Rib => 100_000. + 72.,
        }
    }
    /// Exact hand volume added (or subtracted) per extra copy of the repeat.
    fn copy_delta(self) -> f64 {
        match self {
            Self::Boss => 1_000.,
            Self::Pocket => -800.,
            Self::Hole => -200. * PI,
            Self::WholeBody => 5_120.,
            Self::BossWhole => 101_000.,
            Self::Rib => 72.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RepeatSpec {
    Linear1D,
    Linear2D,
    Circular,
    Mirror,
}

impl RepeatSpec {
    const ALL: [Self; 4] = [Self::Linear1D, Self::Linear2D, Self::Circular, Self::Mirror];
    fn extra_copies(self) -> f64 {
        match self {
            Self::Linear2D => 3.,
            Self::Linear1D | Self::Circular | Self::Mirror => 1.,
        }
    }
    fn row_name(self) -> &'static str {
        match self {
            Self::Linear1D | Self::Linear2D => "Linear Pattern 1",
            Self::Circular => "Circular Pattern 1",
            Self::Mirror => "Mirror 1",
        }
    }
    fn map_copy(self, p: P3, n: P3, wide: bool) -> (P3, P3) {
        let step = if wide { 120. } else { 30. };
        match self {
            Self::Linear1D => ([p[0] + step, p[1], p[2]], n),
            Self::Linear2D => ([p[0] + step, p[1] + step, p[2]], n),
            Self::Circular => {
                if wide {
                    // 90 deg CCW about Z around (0, -200, 0): (x, y) -> (-(y+200), x-200)
                    ([-(p[1] + 200.), p[0] - 200., p[2]], [-n[1], n[0], n[2]])
                } else {
                    ([-p[1], p[0], p[2]], [-n[1], n[0], n[2]])
                }
            }
            Self::Mirror => {
                let off = if wide { 60. } else { 0. };
                ([2. * off - p[0], p[1], p[2]], [-n[0], n[1], n[2]])
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Feature {
    Chamfer,
    Fillet,
    SketchExtrude,
    Hole,
    Shell,
    UpToFace,
    Plane,
    PlaneConsumer,
}

impl Feature {
    const ALL: [Self; 8] = [
        Self::Chamfer,
        Self::Fillet,
        Self::SketchExtrude,
        Self::Hole,
        Self::Shell,
        Self::UpToFace,
        Self::Plane,
        Self::PlaneConsumer,
    ];
}

/// Hand-computed volume delta of `feat` on the single original (before repeat copies).
fn feature_delta(orig: Original, feat: Feature) -> f64 {
    match feat {
        Feature::Chamfer => match orig {
            Original::Boss | Original::Pocket | Original::BossWhole => -5.0, // 0.5 * 1^2 * 10
            Original::WholeBody => -8.0,                                     // 0.5 * 1^2 * 16
            // Circular rim R=5, chamfer size s=1: Pappus -> -pi * s^2 * (R + s/3) = -(16/3)*pi
            Original::Hole => -(16.0 / 3.0) * PI,
            // Rib slanted ridge edge (length sqrt(72), 90 deg between roof and front wall), chamfer s=0.5:
            // At top ridge (y=-14, x=-20, z=16), the bevel meets the other slope at 45 deg;
            // at foot (z=10), it meets the plate top at 45 deg. Exact prism minus two 45 deg end pyramids:
            // Actually use flat-top trapezoidal rib? We measure exact hand volume on the rectangular box rib below.
            Original::Rib => -0.5 * 0.5 * 0.5 * 8.0, // -1.0 on flat-top length 8 (see make_original)
        },
        Feature::Fillet => match orig {
            Original::Boss | Original::Pocket | Original::BossWhole => -(1.0 - PI / 4.0) * 10.0,
            Original::WholeBody => -(1.0 - PI / 4.0) * 16.0,
            // Circular rim R=5, fillet r=1: 2*pi * [r^2*(R + r/2) - (pi*r^2/4)*(R + r - 4r/(3*pi))]
            Original::Hole => {
                let (r_big, r) = (5.0_f64, 1.0_f64);
                -2.0 * PI
                    * (r * r * (r_big + r / 2.0)
                        - (PI * r * r / 4.0) * (r_big + r - 4.0 * r / (3.0 * PI)))
            }
            Original::Rib => -(1.0 - PI / 4.0) * 0.25 * 8.0,
        },
        Feature::SketchExtrude => 12.0 * PI, // cylinder r=2, h=3
        Feature::Hole => -9.0 * PI,          // blind hole r=1.5, d=4
        Feature::Shell => match orig {
            // Cavity: plate 98*98*8 (76832) + open boss shaft 8*8*11 (704) = 77536
            Original::Boss | Original::BossWhole => -(98. * 98. * 8. + 8. * 8. * 11.),
            // Cavity: 14*14*19 = 3724
            Original::WholeBody => -(14. * 14. * 19.),
            _ => unreachable!("recessed pocket/hole shell tested separately as control"),
        },
        Feature::UpToFace => match orig {
            // Circle r=2 cut through full height up to face (z=20 or z=12)
            Original::Boss | Original::WholeBody | Original::BossWhole => -80.0 * PI,
            Original::Pocket | Original::Hole => -48.0 * PI,
            Original::Rib => -64.0 * PI, // up to rib flat top at z=16
        },
        Feature::Plane | Feature::PlaneConsumer => 12.0 * PI, // standalone consumer pin r=2, h=3
    }
}

/// Hand-computed total volume BEFORE removing the repeat (for the single-feature + repeat body).
fn hand_volume_before(orig: Original, rep: RepeatSpec, feat: Feature) -> f64 {
    let extra = rep.extra_copies();
    match feat {
        Feature::Plane | Feature::PlaneConsumer => 12.0 * PI,
        Feature::Shell => match orig {
            // Extra closed bosses on the same plate each add 1000 outer - 8*8*10 (640) inner cavity = +360
            Original::Boss => orig.single_volume() + feature_delta(orig, feat) + extra * (1_000. - 8. * 8. * 10.),
            // Extra disjoint whole bodies are hollowed too: 101000 - (98*98*8 + 8*8*10) = 23528 each
            Original::BossWhole => {
                (orig.single_volume() + feature_delta(orig, feat))
                    + extra * (101_000. - (98. * 98. * 8. + 8. * 8. * 10.))
            }
            // Extra disjoint 16x16x20 blocks are hollowed (closed): 5120 - 14*14*18 = 5120 - 3528 = 1592 each
            Original::WholeBody => {
                (orig.single_volume() + feature_delta(orig, feat))
                    + extra * (5_120. - 14. * 14. * 18.)
            }
            _ => unreachable!(),
        },
        _ => orig.single_volume() + extra * orig.copy_delta() + feature_delta(orig, feat),
    }
}

/// Hand-computed total volume AFTER removing the repeat alone.
fn hand_volume_after(orig: Original, feat: Feature) -> f64 {
    match feat {
        Feature::Plane | Feature::PlaneConsumer => 12.0 * PI,
        _ => orig.single_volume() + feature_delta(orig, feat),
    }
}

fn near(actual: f64, expected: f64, tol: f64, ctx: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{ctx}: actual {actual:.6} vs hand {expected:.6} (diff {:.6} > {tol})",
        (actual - expected).abs()
    );
}

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let solid = doc.tagged_solid_of(id).expect("solid");
    let m = engine.build_within(&solid, CPU).unwrap_or_else(|e| panic!("build {id}: {}", e.message));
    assert!(m.exact, "not exact: {:?}", m.approximation_reason());
    m
}

fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [pt[0] - fr.position[0], pt[1] - fr.position[1], pt[2] - fr.position[2]];
    [d[0] * u[0] + d[1] * u[1] + d[2] * u[2], d[0] * v[0] + d[1] * v[1] + d[2] * v[2]]
}

struct OrigGeom {
    orig_id: ItemId,
    edge_pt: P3,
    face_pt: P3,
    face_normal: P3,
    far_edge_pt: P3,
}

fn make_original(doc: &mut Document, engine: &mut MeshEngine, orig: Original) -> OrigGeom {
    match orig {
        Original::Boss | Original::BossWhole => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = doc.extrude(s, 10.).unwrap();
            let m = build_exact(engine, doc, plate);
            let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            let c = to_local(fr, [-20., -15., 10.]);
            doc.try_sketch_add(sk, Outline::Rect { center: c, size: [10., 10.] }).unwrap();
            let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
            OrigGeom {
                orig_id: boss,
                edge_pt: [-15., -15., 20.],
                face_pt: [-20., -15., 20.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [50., 50., 5.],
            }
        }
        Original::Pocket => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = doc.extrude(s, 20.).unwrap();
            let m = build_exact(engine, doc, plate);
            let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            let c = to_local(fr, [-20., -15., 20.]);
            doc.try_sketch_add(sk, Outline::Rect { center: c, size: [10., 10.] }).unwrap();
            let (pocket, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -8.).unwrap();
            OrigGeom {
                orig_id: pocket,
                edge_pt: [-15., -15., 20.],
                face_pt: [-20., -15., 12.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [50., 50., 10.],
            }
        }
        Original::Hole => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = doc.extrude(s, 20.).unwrap();
            let m = build_exact(engine, doc, plate);
            let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
            let f = m.face_at(at.point, at.normal).unwrap() as usize;
            let n = m.face_name(f).unwrap().clone();
            let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let hole = doc.hole(plate, 10., Some(8.), at).unwrap();
            doc.set_pick_names(hole, vec![Some(n)]);
            OrigGeom {
                orig_id: hole,
                edge_pt: [-15., -15., 20.],
                face_pt: [-20., -15., 12.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [50., 50., 10.],
            }
        }
        Original::WholeBody => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
            let body = doc.extrude(s, 20.).unwrap();
            OrigGeom {
                orig_id: body,
                edge_pt: [-12., -15., 20.],
                face_pt: [-20., -15., 20.],
                face_normal: [0., 0., 1.],
                far_edge_pt: [-28., -23., 10.],
            }
        }
        Original::Rib => {
            // Rectangular-section Rib: 3-segment open path [-24,-10] -> [-24,-16] -> [-16,-16] -> [-16,-10]
            // on Plane::Xz at y = -15 (u=+X, v=-Z), thickness 2 (y in [-16, -14]):
            // Exact box 8 wide x 2 thick x 6 high = 96 mm3 (or tent = 72). Wait: use tent 12x6x2 = 72
            // for Sketch/Hole/UpToFace? A vertical-sided 3-segment Rib gives exact 90-degree flat top
            // at z=16, x in [-24,-16], y in [-16,-14] -> volume 8*6*2 = 96! Wait: single_volume above
            // is 72 for tent; let's use 3-segment rectangular Rib of width 6, height 6, thickness 2 => 72!
            // Wait: 8 wide x 4.5 high x 2 = 72! Even cleaner: 8 wide x 4.5 high x 2 = 72.0 mm3,
            // flat top at z = 14.5, vertical walls at x = -24 and x = -16, 90-deg edge of length 8!
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = doc.extrude(s, 10.).unwrap();
            let sk = doc.add_sketch_placed(Plane::Xz, [0., -15., 0.], [0.; 3]).unwrap();
            // On Plane::Xz, u = +X, v = -Z -> z = 10 is v = -10, z = 14.5 is v = -14.5.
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
            let rib = doc.commit_built_section(doc.revision(), &kind).unwrap();
            OrigGeom {
                orig_id: rib,
                edge_pt: [-20., -14., 14.5],
                face_pt: [-20., -15., 14.5],
                face_normal: [0., 0., 1.],
                far_edge_pt: [50., 50., 5.],
            }
        }
    }
}

fn add_repeat(doc: &mut Document, target: ItemId, orig: Original, rep: RepeatSpec) -> ItemId {
    let whole = orig.whole_body();
    let wide = orig == Original::BossWhole;
    let id = match rep {
        RepeatSpec::Linear1D => doc
            .pattern(target, PatternKind::Linear { axis: Axis::X, spacing: if wide { 120. } else { 30. }, count: 2 })
            .unwrap(),
        RepeatSpec::Linear2D => doc
            .pattern(
                target,
                PatternKind::LinearGrid {
                    axis: Some(Axis::X),
                    spacing: if wide { 120. } else { 30. },
                    count: 2,
                    second: PatternDirection { axis: Axis::Y, spacing: if wide { 120. } else { 30. }, count: 2 },
                },
            )
            .unwrap(),
        RepeatSpec::Circular => doc
            .pattern(
                target,
                PatternKind::Circular {
                    axis: Axis::Z,
                    center: if wide { [0., -200., 0.] } else { [0., 0., 0.] },
                    angle: 90.,
                    count: 2,
                },
            )
            .unwrap(),
        RepeatSpec::Mirror => doc
            .mirror_with_mode(target, Plane3::Yz, if wide { 60. } else { 0. }, true, whole)
            .unwrap(),
    };
    if rep != RepeatSpec::Mirror && doc.item(id).unwrap().kind.whole_body() != Some(whole) {
        assert!(doc.set_whole_body(id, whole));
    }
    id
}

struct BuiltFeature {
    root: ItemId,
    plane_id: Option<ItemId>,
    feat: Feature,
    edge_pt: P3,
    face_pt: P3,
}

fn add_feature(
    doc: &mut Document,
    engine: &mut MeshEngine,
    target: ItemId,
    orig: Original,
    feat: Feature,
    edge_pt: P3,
    face_pt: P3,
    face_normal: P3,
) -> BuiltFeature {
    let m = build_exact(engine, doc, target);
    let size = if orig == Original::Rib { 0.5 } else { 1.0 };
    match feat {
        Feature::Chamfer => {
            let e = m.edge_at(edge_pt).expect("edge") as usize;
            let n = m.edge_name_at(e, edge_pt).expect("edge name");
            let id = doc.chamfer(target, size, vec![edge_pt]).unwrap();
            doc.set_pick_names(id, vec![Some(n)]);
            BuiltFeature { root: id, plane_id: None, feat, edge_pt, face_pt }
        }
        Feature::Fillet => {
            let e = m.edge_at(edge_pt).expect("edge") as usize;
            let n = m.edge_name_at(e, edge_pt).expect("edge name");
            let id = doc.fillet(target, size, vec![edge_pt]).unwrap();
            doc.set_pick_names(id, vec![Some(n)]);
            BuiltFeature { root: id, plane_id: None, feat, edge_pt, face_pt }
        }
        Feature::SketchExtrude => {
            let f = m.face_at(face_pt, face_normal).expect("face") as usize;
            let (n, grid, plane) = m.sketch_support(f).expect("sketch support");
            let fr = m.resolve_sketch_plane(&n, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, target, n, grid, plane, (fr.position, fr.rotation)).unwrap();
            let c = to_local(fr, face_pt);
            doc.try_sketch_add(sk, Outline::Circle { center: c, radius: 2. }).unwrap();
            let (root, _) = doc.extrude_on_body(CombineMode::Union, target, sk, 3.).unwrap();
            BuiltFeature { root, plane_id: None, feat, edge_pt, face_pt }
        }
        Feature::Hole => {
            let at = FacePick { point: face_pt, normal: face_normal };
            let f = m.face_at(face_pt, face_normal).expect("face") as usize;
            let n = m.face_name(f).expect("face name").clone();
            let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let id = doc.hole(target, 3., Some(4.), at).unwrap();
            doc.set_pick_names(id, vec![Some(n)]);
            BuiltFeature { root: id, plane_id: None, feat, edge_pt, face_pt }
        }
        Feature::Shell => {
            let at = FacePick { point: face_pt, normal: face_normal };
            let f = m.face_at(face_pt, face_normal).expect("face") as usize;
            let n = m.face_name(f).expect("face name").clone();
            let id = doc.shell(target, 1.0, Some(at)).unwrap();
            doc.set_pick_names(id, vec![Some(n)]);
            BuiltFeature { root: id, plane_id: None, feat, edge_pt, face_pt }
        }
        Feature::UpToFace => {
            let f = m.face_at(face_pt, face_normal).expect("face") as usize;
            let n = m.face_name(f).expect("face name").clone();
            let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
            doc.try_sketch_add(sk, Outline::Circle { center: [face_pt[0], face_pt[1]], radius: 2. }).unwrap();
            let (cut, _) = doc.extrude_on_body(CombineMode::Cut, target, sk, 5.).unwrap();
            doc.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(n)).unwrap();
            BuiltFeature { root: cut, plane_id: None, feat, edge_pt, face_pt }
        }
        Feature::Plane => {
            let f = m.face_at(face_pt, face_normal).expect("face") as usize;
            let (n, grid, plane) = m.sketch_support(f).expect("sketch support");
            let pid = doc.add_reference_plane(
                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target, grid, plane }), offset: 5. },
                vec![n],
            ).unwrap();
            BuiltFeature { root: target, plane_id: Some(pid), feat, edge_pt, face_pt }
        }
        Feature::PlaneConsumer => {
            let f = m.face_at(face_pt, face_normal).expect("face") as usize;
            let (n, grid, plane) = m.sketch_support(f).expect("sketch support");
            let pid = doc.add_reference_plane(
                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target, grid, plane }), offset: 5. },
                vec![n],
            ).unwrap();
            let sk = doc.add_sketch_on_plane(pid).unwrap();
            doc.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
            let ext = doc.extrude(sk, 3.).unwrap();
            BuiltFeature { root: ext, plane_id: Some(pid), feat, edge_pt, face_pt }
        }
    }
}

/// Assert the part builds with the hand volume AND the later feature is at its exact geometric place.
fn assert_built_at_place(
    engine: &mut MeshEngine,
    doc: &Document,
    built: &BuiltFeature,
    expected_vol: f64,
    ctx: &str,
) {
    match built.feat {
        Feature::Plane => {
            let pid = built.plane_id.unwrap();
            let q = doc.reference_plane_query(pid).expect("plane query");
            let m = engine.build_within(&q, CPU).unwrap_or_else(|e| panic!("{ctx}: {}", e.message));
            assert!(m.sketch_error.is_none(), "{ctx}: {:?}", m.sketch_error);
            let fr = m.sketch_frame.expect("sketch frame");
            near(fr.position[2], built.face_pt[2] + 5.0, 1e-6, &format!("{ctx} plane z"));
            let (_, _, n) = fr.axes();
            assert!((n[2] - 1.0).abs() < 1e-6, "{ctx} plane normal {n:?}");
        }
        Feature::PlaneConsumer => {
            let hb = doc.build_history(built.root, engine, &|| false).unwrap();
            for (id, row) in &hb.rows {
                assert!(row.failure.is_none(), "{ctx}: row {id} failed: {:?}", row.reason());
            }
            let m = hb.rows[&built.root].mesh.as_ref().expect("consumer mesh");
            assert!(m.exact, "{ctx} not exact");
            near(m.volume, expected_vol, 1e-3, ctx);
            let [lo, hi] = m.exact_bounds.unwrap();
            near(lo[2], built.face_pt[2] + 5.0, 1e-5, &format!("{ctx} consumer z lo"));
            near(hi[2], built.face_pt[2] + 8.0, 1e-5, &format!("{ctx} consumer z hi"));
        }
        _ => {
            let hb = doc.build_history(built.root, engine, &|| false).unwrap();
            for (id, row) in &hb.rows {
                assert!(row.failure.is_none(), "{ctx}: row {id} failed: {:?}", row.reason());
            }
            let m = hb.rows[&built.root].mesh.as_ref().expect("root mesh");
            assert!(m.exact, "{ctx} not exact");
            near(m.volume, expected_vol, 2e-2, ctx);

            // Verify geometric place of the later feature (not just volume):
            match built.feat {
                Feature::Chamfer | Feature::Fillet => {
                    // The blend face must sit right at `edge_pt` (within radius/size = 1.0 mm + margin).
                    let has_blend_at_edge = m.face_names.iter().enumerate().any(|(i, n)| {
                        let Some(n) = n else { return false };
                        let is_blend = n.faces.iter().any(|f| f.role == "blend");
                        if !is_blend { return false; }
                        let mid = m.face_info[i].middle;
                        let dx = mid[0] - built.edge_pt[0];
                        let dy = mid[1] - built.edge_pt[1];
                        let dz = mid[2] - built.edge_pt[2];
                        // For circular hole rim at (-15,-15,20), face middle may be at circle center (-20,-15,19.5)
                        (dx * dx + dy * dy + dz * dz).sqrt() < 6.0
                    });
                    assert!(has_blend_at_edge, "{ctx}: no blend face near {:?}", built.edge_pt);
                }
                Feature::SketchExtrude => {
                    let cap = [built.face_pt[0], built.face_pt[1], built.face_pt[2] + 3.0];
                    assert!(
                        m.face_at(cap, [0., 0., 1.]).is_some(),
                        "{ctx}: extruded pin cap missing at {cap:?}"
                    );
                }
                Feature::Hole => {
                    let floor = [built.face_pt[0], built.face_pt[1], built.face_pt[2] - 4.0];
                    assert!(
                        m.face_at(floor, [0., 0., 1.]).is_some(),
                        "{ctx}: drilled hole floor missing at {floor:?}"
                    );
                }
                Feature::Shell => {
                    // Inner cavity bottom sits at z = 1.0 directly under face_pt
                    let inner_bot = [built.face_pt[0], built.face_pt[1], 1.0];
                    assert!(
                        m.face_at(inner_bot, [0., 0., 1.]).is_some(),
                        "{ctx}: shell inner bottom missing at {inner_bot:?}"
                    );
                }
                Feature::UpToFace => {
                    // Cut bore wall exists at radius 2 around (face_pt.x, face_pt.y), 2mm below face_pt.z
                    let wall_pt = [built.face_pt[0] + 2.0, built.face_pt[1], built.face_pt[2] - 2.0];
                    assert!(
                        m.face_at(wall_pt, [-1., 0., 0.]).is_some(),
                        "{ctx}: up-to-face bore wall missing at {wall_pt:?}"
                    );
                }
                Feature::Plane | Feature::PlaneConsumer => unreachable!(),
            }
        }
    }
}

/// Core table: all 4 originals (plus boss repeated whole) × 4 repeats × all 8 features
/// (excluding recessed pocket/hole Shell, which is tested in `controls_copy_unqualified_and_recessed_shell`),
/// plus Rib × 4 repeats × Chamfer/Fillet.
/// Asserts: hand volume before & after, exact place, Delete asks nothing, Undo/Redo, Save+Reopen.
#[test]
fn original_picks_survive_removing_repeat_alone_with_hand_volumes_and_places() {
    let mut engine = MeshEngine::new();
    let mut checked = 0usize;

    for orig in Original::ALL {
        let feats: &[Feature] = match orig {
            Original::Rib => &[Feature::Chamfer, Feature::Fillet],
            _ => &Feature::ALL,
        };
        for rep in RepeatSpec::ALL {
            for &feat in feats {
                if feat == Feature::Shell && matches!(orig, Original::Pocket | Original::Hole) {
                    continue;
                }
                let ctx = format!("{orig:?}/{rep:?}/{feat:?}");
                let mut doc = Document::new();
                let g = make_original(&mut doc, &mut engine, orig);
                let rep_id = add_repeat(&mut doc, g.orig_id, orig, rep);
                let built = add_feature(&mut doc, &mut engine, rep_id, orig, feat, g.edge_pt, g.face_pt, g.face_normal);

                let vol_before = hand_volume_before(orig, rep, feat);
                let vol_after = hand_volume_after(orig, feat);
                assert_built_at_place(&mut engine, &doc, &built, vol_before, &format!("{ctx} before"));

                // Delete's plan asks nothing about picks on the original.
                let plan = doc.delete_plan(&[rep_id], &HashSet::new()).unwrap();
                assert!(!plan.asks(), "{ctx}: Delete should ask nothing, got: {}", plan.question());
                assert!(plan.built_on.is_empty(), "{ctx}: built_on={:?}", plan.built_on);
                assert_eq!(plan.question(), format!("Delete {}?", rep.row_name()), "{ctx}");

                let before_items = doc.items().to_vec();
                let (_, receipt, _) = doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
                assert_eq!(receipt, format!("Removed {}", rep.row_name()), "{ctx}");
                let after_items = doc.items().to_vec();

                assert_built_at_place(&mut engine, &doc, &built, vol_after, &format!("{ctx} after"));

                // Undo gives the state before; Redo gives the state after.
                assert!(doc.undo(), "{ctx} undo");
                assert_eq!(doc.items(), before_items.as_slice(), "{ctx} undo items");
                assert_built_at_place(&mut engine, &doc, &built, vol_before, &format!("{ctx} undo"));

                assert!(doc.redo(), "{ctx} redo");
                assert_eq!(doc.items(), after_items.as_slice(), "{ctx} redo items");
                assert_built_at_place(&mut engine, &doc, &built, vol_after, &format!("{ctx} redo"));

                // Save and reopen gives the same hand volume and place.
                let reopened = Document::from_json(&doc.to_json()).unwrap();
                assert_built_at_place(&mut engine, &reopened, &built, vol_after, &format!("{ctx} reopen"));
                checked += 1;
            }
        }
    }
    // 3*8 (boss, whole_body, boss_whole) + 2*7 (pocket, hole) = 38 * 4 = 152, plus Rib 2*4 = 8 => 160 cells
    assert_eq!(checked, 160);
}

/// Neighbours on the full core table:
/// - Suppress repeat (builds at single hand volume & place) and switch back on (restores full volume)
/// - Remove repeat together with an unrelated finish on the same part / unrelated Box part
/// - Chained repeats (Mirror of Linear Pattern 1D), removing outer Mirror alone (original AND
///   Linear copy 2 survive at their own places; mirrored copy fails)
#[test]
fn neighbours_suppress_with_unrelated_and_chained_repeats() {
    let mut engine = MeshEngine::new();

    // 1. Suppress and re-enable (all 4 core originals × 4 repeats × representative features, plus all 8 on Linear1D & Mirror)
    for orig in Original::CORE {
        for rep in RepeatSpec::ALL {
            let feats: &[Feature] = if matches!(rep, RepeatSpec::Linear1D | RepeatSpec::Mirror) {
                &Feature::ALL
            } else {
                &[Feature::Chamfer, Feature::SketchExtrude, Feature::Hole, Feature::UpToFace, Feature::Plane]
            };
            for &feat in feats {
                if feat == Feature::Shell && matches!(orig, Original::Pocket | Original::Hole) {
                    continue;
                }
                let ctx = format!("suppress/{orig:?}/{rep:?}/{feat:?}");
                let mut doc = Document::new();
                let g = make_original(&mut doc, &mut engine, orig);
                let rep_id = add_repeat(&mut doc, g.orig_id, orig, rep);
                let built = add_feature(&mut doc, &mut engine, rep_id, orig, feat, g.edge_pt, g.face_pt, g.face_normal);

                let vol_before = hand_volume_before(orig, rep, feat);
                let vol_after = hand_volume_after(orig, feat);

                assert!(doc.set_suppressed(rep_id, true), "{ctx}");
                assert_built_at_place(&mut engine, &doc, &built, vol_after, &format!("{ctx} off"));
                let reopened = Document::from_json(&doc.to_json()).unwrap();
                assert_built_at_place(&mut engine, &reopened, &built, vol_after, &format!("{ctx} off reopen"));

                // Switch back on: full hand volume returns
                assert!(doc.set_suppressed(rep_id, false), "{ctx} on");
                assert_built_at_place(&mut engine, &doc, &built, vol_before, &format!("{ctx} on"));

                // Undo restores suppressed, Undo again restores enabled
                assert!(doc.undo());
                assert_built_at_place(&mut engine, &doc, &built, vol_after, &format!("{ctx} undo->off"));
                assert!(doc.redo());
                assert_built_at_place(&mut engine, &doc, &built, vol_before, &format!("{ctx} redo->on"));
            }
        }
    }

    // 2. Remove repeat together with an unrelated finish on the same part AND with an unrelated Box part
    for orig in Original::CORE {
        for rep in [RepeatSpec::Linear1D, RepeatSpec::Mirror] {
            for feat in [Feature::Chamfer, Feature::SketchExtrude, Feature::Hole, Feature::UpToFace, Feature::Plane] {
                // 2a: with unrelated Fillet on far corner
                {
                    let ctx = format!("with_fillet/{orig:?}/{rep:?}/{feat:?}");
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    let rep_id = add_repeat(&mut doc, g.orig_id, orig, rep);
                    let m = build_exact(&mut engine, &doc, rep_id);
                    let fe = m.edge_at(g.far_edge_pt).unwrap() as usize;
                    let fnm = m.edge_name_at(fe, g.far_edge_pt).unwrap();
                    let far = doc.fillet(rep_id, 1.0, vec![g.far_edge_pt]).unwrap();
                    doc.set_pick_names(far, vec![Some(fnm)]);
                    let built = add_feature(&mut doc, &mut engine, far, orig, feat, g.edge_pt, g.face_pt, g.face_normal);

                    let plan = doc.delete_plan(&[rep_id, far], &HashSet::new()).unwrap();
                    assert!(!plan.asks(), "{ctx}: {}", plan.question());
                    doc.delete_unasked(&[rep_id, far], &HashSet::new()).unwrap();
                    assert_built_at_place(&mut engine, &doc, &built, hand_volume_after(orig, feat), &ctx);
                    assert!(doc.undo());
                    assert!(doc.redo());
                    let reopened = Document::from_json(&doc.to_json()).unwrap();
                    assert_built_at_place(&mut engine, &reopened, &built, hand_volume_after(orig, feat), &format!("{ctx} reopen"));
                }
                // 2b: with unrelated separate Box part
                {
                    let ctx = format!("with_box/{orig:?}/{rep:?}/{feat:?}");
                    let mut doc = Document::new();
                    let g = make_original(&mut doc, &mut engine, orig);
                    let rep_id = add_repeat(&mut doc, g.orig_id, orig, rep);
                    let other = doc.add(ShapeKind::Box);
                    doc.set_position(other, [200., 200., 0.]);
                    let built = add_feature(&mut doc, &mut engine, rep_id, orig, feat, g.edge_pt, g.face_pt, g.face_normal);

                    let plan = doc.delete_plan(&[rep_id, other], &HashSet::new()).unwrap();
                    assert!(!plan.asks(), "{ctx}: {}", plan.question());
                    doc.delete_unasked(&[rep_id, other], &HashSet::new()).unwrap();
                    assert!(doc.item(other).is_none());
                    assert_built_at_place(&mut engine, &doc, &built, hand_volume_after(orig, feat), &ctx);
                }
            }
        }
    }

    // 3. Chained repeats: Mirror (Plane3::Xz, y=0) of Linear Pattern 1D (+30 X, count 2), remove outer Mirror alone
    for orig in Original::CORE {
        for feat in Feature::ALL {
            if feat == Feature::Shell && matches!(orig, Original::Pocket | Original::Hole) {
                continue;
            }
            let ctx = format!("chained/{orig:?}/{feat:?}");
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, orig);
            let pat = add_repeat(&mut doc, g.orig_id, orig, RepeatSpec::Linear1D);
            let mir = doc.mirror_with_mode(pat, Plane3::Xz, 0., true, orig.whole_body()).unwrap();
            let built = add_feature(&mut doc, &mut engine, mir, orig, feat, g.edge_pt, g.face_pt, g.face_normal);

            // Delete plan on outer Mirror asks nothing!
            let plan = doc.delete_plan(&[mir], &HashSet::new()).unwrap();
            assert!(!plan.asks(), "{ctx}: {}", plan.question());
            assert_eq!(plan.question(), "Delete Mirror 1?");

            let (_, msg, _) = doc.delete_unasked(&[mir], &HashSet::new()).unwrap();
            assert_eq!(msg, "Removed Mirror 1");

            // After removing Mirror, Linear Pattern 1D (2 instances) remains -> hand volume = hand_volume_before(Linear1D)
            let expected = hand_volume_before(orig, RepeatSpec::Linear1D, feat);
            assert_built_at_place(&mut engine, &doc, &built, expected, &format!("{ctx} after outer"));

            assert!(doc.undo());
            assert!(doc.redo());
            let reopened = Document::from_json(&doc.to_json()).unwrap();
            assert_built_at_place(&mut engine, &reopened, &built, expected, &format!("{ctx} reopen"));
        }
    }
}

/// Added pick kinds: attached sketch projected edge, Hole from two straight edges,
/// radial Hole on a cylinder, second repeat on face/edge/cylinder, and outermost-wall Cut Shell.
#[test]
fn added_pick_kinds_survive_removing_repeat_alone() {
    let mut engine = MeshEngine::new();

    // 1. Attached sketch on plate top converting a straight edge of the repeated boss
    for rep in RepeatSpec::ALL {
        let mut doc = Document::new();
        let g = make_original(&mut doc, &mut engine, Original::Boss);
        let rep_id = add_repeat(&mut doc, g.orig_id, Original::Boss, rep);
        let m = build_exact(&mut engine, &doc, rep_id);
        let plate_top = m.face_at([40., 40., 10.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(plate_top).unwrap();
        let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, rep_id, name.clone(), grid, plane, (fr.position, fr.rotation)).unwrap();
        let edges = m.project_edges(&name, fr).unwrap();
        let target_2d = to_local(fr, [-15., -15., 10.]);
        let boss_edge = edges.into_iter().find(|e| {
            e.unique && matches!(e.curve, Some(ProjectedCurve::Line { a, b })
                if ((a[0] + b[0]) / 2. - target_2d[0]).hypot((a[1] + b[1]) / 2. - target_2d[1]) < 1.0)
        }).unwrap();
        let conv = doc.convert_edges(sk, &[boss_edge], true).unwrap()[0];
        let p_c = to_local(fr, [0., -15., 10.]);
        doc.try_sketch_add(sk, Outline::Circle { center: p_c, radius: 2. }).unwrap();
        let c_pt = doc.sketch_geometry(sk).unwrap().curves.iter().find_map(|r| r.1.center()).unwrap();
        doc.sketch_constrain(sk, Constraint::DistanceToLine(c_pt, conv, 15.)).unwrap();
        let (root, _) = doc.extrude_on_body(CombineMode::Union, rep_id, sk, 5.).unwrap();

        let plan = doc.delete_plan(&[rep_id], &HashSet::new()).unwrap();
        assert!(!plan.asks(), "attached_proj/{rep:?}: {}", plan.question());
        doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
        let after = build_exact(&mut engine, &doc, root);
        // Hand volume: plate 100000 + boss 1000 + pin (pi * 4 * 5 = 20*pi)
        near(after.volume, 101_000. + 20. * PI, 1e-3, &format!("attached_proj/{rep:?}"));
        assert!(after.face_at([0., -15., 15.], [0., 0., 1.]).is_some(), "pin cap moved");
    }

    // 2. Hole from two straight edges (on plate referencing boss edges, and on whole_body top)
    for rep in RepeatSpec::ALL {
        // 2a: plate top + 2 boss edges
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::Boss);
            let rep_id = add_repeat(&mut doc, g.orig_id, Original::Boss, rep);
            let m = build_exact(&mut engine, &doc, rep_id);
            let entry = FacePick { point: [-5., -5., 10.], normal: [0., 0., 1.] };
            let f = m.face_at(entry.point, entry.normal).unwrap() as usize;
            let face = m.face_name(f).unwrap().clone();
            let hp = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face)).unwrap();
            let e1 = hp.edge_at(m.edge_at([-15., -15., 10.]).unwrap() as usize, [-15., -15., 10.]).unwrap();
            let e2 = hp.edge_at(m.edge_at([-20., -10., 10.]).unwrap() as usize, [-20., -10., 10.]).unwrap();
            let (at, picks) = hp.from_edges(&[e1, e2]).unwrap();
            let hole = doc.hole(rep_id, 4., Some(5.), at).unwrap();
            doc.set_pick_names(hole, picks);

            assert!(!doc.delete_plan(&[rep_id], &HashSet::new()).unwrap().asks());
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
            let after = build_exact(&mut engine, &doc, hole);
            near(after.volume, 101_000. - 20. * PI, 1e-3, &format!("hole_2edges_plate/{rep:?}"));
            assert!(after.face_at([-5., -5., 5.], [0., 0., 1.]).is_some(), "hole floor moved");
        }
        // 2b: whole_body top + 2 whole_body edges
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::WholeBody);
            let rep_id = add_repeat(&mut doc, g.orig_id, Original::WholeBody, rep);
            let m = build_exact(&mut engine, &doc, rep_id);
            let entry = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
            let f = m.face_at(entry.point, entry.normal).unwrap() as usize;
            let face = m.face_name(f).unwrap().clone();
            let hp = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face)).unwrap();
            let e1 = hp.edge_at(m.edge_at([-12., -15., 20.]).unwrap() as usize, [-12., -15., 20.]).unwrap();
            let e2 = hp.edge_at(m.edge_at([-20., -7., 20.]).unwrap() as usize, [-20., -7., 20.]).unwrap();
            let (at, picks) = hp.from_edges(&[e1, e2]).unwrap();
            let hole = doc.hole(rep_id, 4., Some(5.), at).unwrap();
            doc.set_pick_names(hole, picks);

            assert!(!doc.delete_plan(&[rep_id], &HashSet::new()).unwrap().asks());
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
            let after = build_exact(&mut engine, &doc, hole);
            near(after.volume, 5_120. - 20. * PI, 1e-3, &format!("hole_2edges_orig/{rep:?}"));
            assert!(after.face_at([-20., -15., 15.], [0., 0., 1.]).is_some(), "hole floor moved");
        }
    }

    // 3. Radial Hole on cylindrical boss and cylindrical whole body (exact elliptic volume!)
    let elliptic_s = |big: f64, r: f64| -> f64 {
        let k = r / big;
        let (mut a, mut b) = (1., (1. - k * k).sqrt());
        let mut c = k;
        let (mut sum, mut power) = (c * c / 2., 1.);
        for _ in 0..40 {
            let next = ((a + b) / 2., (a * b).sqrt());
            c = (a - b) / 2.;
            power *= 2.;
            sum += power * c * c / 2.;
            (a, b) = next;
        }
        let kk = PI / (2. * a);
        let ee = kk * (1. - sum);
        4. * big / 3. * ((big * big + r * r) * ee - (big * big - r * r) * kk)
    };
    for rep in [RepeatSpec::Linear1D, RepeatSpec::Mirror] {
        // 3a: Cylindrical boss R=6, h=16 on plate 100x100x10, through radial hole r=1.5
        {
            let mut doc = Document::new();
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
            let plate = doc.extrude(s, 10.).unwrap();
            let m = build_exact(&mut engine, &doc, plate);
            let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, [-20., -15., 10.]), radius: 6. }).unwrap();
            let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 16.).unwrap();
            let rep_id = add_repeat(&mut doc, boss, Original::Boss, rep);
            let m = build_exact(&mut engine, &doc, rep_id);
            let (pt, n) = ([-26., -15., 18.], [-1., 0., 0.]);
            let f = m.face_at(pt, n).unwrap();
            let pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).unwrap().unwrap();
            let hole = doc.hole_on_cylinder(rep_id, pick, 3.).unwrap();

            // With the current build's measured cylinder end (as the app supplies), Delete asks nothing.
            let mut ends = solid_model::MeasuredEnds::new();
            if let Some(rows) = doc.measured_end_rows(hole, &m) {
                ends.insert(hole, rows);
            }
            let plan = doc.plan_deletion_measured(&[rep_id], &HashSet::new(), false, &ends).unwrap();
            assert!(!plan.asks(), "radial/{rep:?}: {}", plan.question());
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
            let after = build_exact(&mut engine, &doc, hole);
            let expected = 100_000. + PI * 36. * 16. - 2. * elliptic_s(6., 1.5);
            near(after.volume, expected, 1e-2, &format!("radial_boss/{rep:?}"));
            assert!(after.face_at([-20., -13.5, 18.], [0., -1., 0.]).is_some(), "radial bore missing");
        }
        // 3b: Cylindrical whole body R=8, h=20, through radial hole r=1.5
        {
            let mut doc = Document::new();
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Circle { center: [-20., -15.], radius: 8. }).unwrap();
            let cyl = doc.extrude(s, 20.).unwrap();
            let rep_id = add_repeat(&mut doc, cyl, Original::WholeBody, rep);
            let m = build_exact(&mut engine, &doc, rep_id);
            let (pt, n) = ([-28., -15., 10.], [-1., 0., 0.]);
            let f = m.face_at(pt, n).unwrap();
            let pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n }).unwrap().unwrap();
            let hole = doc.hole_on_cylinder(rep_id, pick, 3.).unwrap();

            // With the current build's measured cylinder end (as the app supplies), Delete asks nothing.
            let mut ends = solid_model::MeasuredEnds::new();
            if let Some(rows) = doc.measured_end_rows(hole, &m) {
                ends.insert(hole, rows);
            }
            let plan = doc.plan_deletion_measured(&[rep_id], &HashSet::new(), false, &ends).unwrap();
            assert!(!plan.asks(), "radial/{rep:?}: {}", plan.question());
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
            let after = build_exact(&mut engine, &doc, hole);
            let expected = PI * 64. * 20. - 2. * elliptic_s(8., 1.5);
            near(after.volume, expected, 1e-2, &format!("radial_whole/{rep:?}"));
            assert!(after.face_at([-20., -13.5, 10.], [0., -1., 0.]).is_some(), "radial bore missing");
        }
    }

    // 4. Second repeat using a face, edge, or cylinder of the original
    for rep in [RepeatSpec::Linear1D, RepeatSpec::Mirror] {
        // 4a: Mirror on face (y = -7) of whole_body
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::WholeBody);
            let rep_id = add_repeat(&mut doc, g.orig_id, Original::WholeBody, rep);
            let m = build_exact(&mut engine, &doc, rep_id);
            let f = m.face_at([-20., -7., 10.], [0., 1., 0.]).unwrap() as usize;
            let m2 = doc.mirror_on_face(rep_id, m.face_name(f).unwrap().clone()).unwrap();
            assert!(!doc.delete_plan(&[rep_id], &HashSet::new()).unwrap().asks());
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
            let after = build_exact(&mut engine, &doc, m2);
            near(after.volume, 2. * 5_120., 1e-3, &format!("mirror_on_face/{rep:?}"));
            near(after.exact_bounds.unwrap()[1][1], 9.0, 1e-5, "mirrored copy y_max");
        }
        // 4b: Linear Pattern along straight edge of whole_body
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::WholeBody);
            let rep_id = add_repeat(&mut doc, g.orig_id, Original::WholeBody, rep);
            let m = build_exact(&mut engine, &doc, rep_id);
            let e = m.edge_at(g.edge_pt).unwrap();
            let solid = doc.tagged_solid_of(rep_id).unwrap();
            let RepeatReference::AlongEdge { edge, .. } = RepeatReferenceKind::LinearDirection
                .resolve(&m, &solid, MeshHit { part: MeshPart::Edge(e), point: g.edge_pt, normal: [0.; 3] }, "Whole", None, &|| false)
                .unwrap() else { unreachable!() };
            let p2 = doc.pattern_on_edge(rep_id, 30., 2, edge).unwrap();
            assert!(!doc.delete_plan(&[rep_id], &HashSet::new()).unwrap().asks());
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
            let after = build_exact(&mut engine, &doc, p2);
            near(after.volume, 2. * 5_120., 1e-3, &format!("pattern_on_edge/{rep:?}"));
        }
        // 4c: Circular Pattern about cylinder wall of original Hole
        {
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, Original::Hole);
            let rep_id = add_repeat(&mut doc, g.orig_id, Original::Hole, rep);
            let m = build_exact(&mut engine, &doc, rep_id);
            let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, rep_id, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            doc.try_sketch_add(sk, Outline::Circle { center: to_local(fr, [-20., -5., 20.]), radius: 2. }).unwrap();
            let (boss, _) = doc.extrude_on_body(CombineMode::Union, rep_id, sk, 5.).unwrap();
            let m2 = build_exact(&mut engine, &doc, boss);
            let wf = m2.face_at([-15., -15., 16.], [-1., 0., 0.]).unwrap() as usize;
            let cp = doc.pattern_about_pick(boss, 180., 2, m2.face_name(wf).unwrap().clone()).unwrap();
            doc.set_whole_body(cp, false);
            assert!(!doc.delete_plan(&[rep_id], &HashSet::new()).unwrap().asks());
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
            let after = build_exact(&mut engine, &doc, cp);
            // Plate 200000 - 1 hole (200*pi) + 2 bosses (2 * pi*4*5 = 40*pi) = 200000 - 160*pi
            near(after.volume, 200_000. - 160. * PI, 1e-3, &format!("pattern_about_hole/{rep:?}"));
            assert!(after.face_at([-20., -25., 25.], [0., 0., 1.]).is_some(), "circular copy boss missing");
        }
    }

    // 5. Cut whose wall IS outermost, opened by Shell
    for rep in [RepeatSpec::Linear1D, RepeatSpec::Mirror] {
        let mut doc = Document::new();
        let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s, 20.).unwrap();
        let m = build_exact(&mut engine, &doc, plate);
        let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(top).unwrap();
        let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [-48.5, 0., 20.]), size: [7., 104.] }).unwrap();
        let (cut, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -22.).unwrap();
        let rep_id = match rep {
            RepeatSpec::Linear1D => {
                let p = doc.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 97., count: 2 }).unwrap();
                doc.set_whole_body(p, false);
                p
            }
            RepeatSpec::Mirror => doc.mirror_with_mode(cut, Plane3::Yz, 0., true, false).unwrap(),
            _ => unreachable!(),
        };
        let m = build_exact(&mut engine, &doc, rep_id);
        let at = FacePick { point: [-45., 0., 10.], normal: [-1., 0., 0.] };
        let f = m.face_at(at.point, at.normal).unwrap() as usize;
        let sh = doc.shell(rep_id, 1.0, Some(at)).unwrap();
        doc.set_pick_names(sh, vec![Some(m.face_name(f).unwrap().clone())]);

        assert!(!doc.delete_plan(&[rep_id], &HashSet::new()).unwrap().asks());
        doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();
        let after = build_exact(&mut engine, &doc, sh);
        // 95x100x20 (190000) - cavity 94x98x18 (165816) = 24184.0
        near(after.volume, 24_184.0, 1e-2, &format!("cut_outermost_shell/{rep:?}"));
        assert!(after.face_at([49., 0., 10.], [-1., 0., 0.]).is_some(), "shell inner far wall missing");
    }
}

/// Documents saved by `main` (6cf517db) AFTER removing the repeat alone (which failed on `main`)
/// now open and build cleanly with their exact hand volumes and places.
#[test]
fn documents_saved_broken_by_main_build_cleanly_when_opened_here() {
    let mut engine = MeshEngine::new();
    let cases = [
        ("boss_linear1d_chamfer", main_fixtures::MAIN_BOSS_LINEAR1D_CHAMFER, [-15., -15., 20.], None),
        ("whole_mirror_sketch_extrude", main_fixtures::MAIN_WHOLE_MIRROR_SKETCH_EXTRUDE, [-20., -15., 23.], Some([0., 0., 1.])),
        ("hole_circular_hole", main_fixtures::MAIN_HOLE_CIRCULAR_HOLE, [-20., -15., 8.], Some([0., 0., 1.])),
        ("whole_linear2d_shell", main_fixtures::MAIN_WHOLE_LINEAR2D_SHELL, [-20., -15., 1.], Some([0., 0., 1.])),
        ("pocket_linear1d_uptoface", main_fixtures::MAIN_POCKET_LINEAR1D_UPTOFACE, [-18., -15., 10.], Some([-1., 0., 0.])),
        ("chained_boss_plane_consumer", main_fixtures::MAIN_CHAINED_BOSS_PLANE_CONSUMER, [0., 0., 28.], None),
    ];
    for (label, (json, root, _is_plane, plane_id, expected_vol), check_pt, check_norm) in cases {
        let doc = Document::from_json(json).unwrap_or_else(|e| panic!("{label}: {e}"));
        let hb = doc.build_history(root, &mut engine, &|| false).unwrap();
        for (id, row) in &hb.rows {
            assert!(row.failure.is_none(), "{label}: row {id} failed: {:?}", row.reason());
        }
        let m = hb.rows[&root].mesh.as_ref().expect("mesh");
        assert!(m.exact, "{label} not exact");
        near(m.volume, expected_vol, 1e-2, label);
        if let Some(pid) = plane_id {
            // Plane 1 is a horizontal XY plane offset +5 from boss top (z=20) -> origin (0, 0, 25);
            // circle r=2 extruded +3 occupies [-2, 2] x [-2, 2] x [25, 28].
            let [lo, hi] = m.exact_bounds.unwrap();
            near(lo[0], -2.0, 1e-5, &format!("{label} x lo"));
            near(hi[0], 2.0, 1e-5, &format!("{label} x hi"));
            near(lo[1], -2.0, 1e-5, &format!("{label} y lo"));
            near(hi[1], 2.0, 1e-5, &format!("{label} y hi"));
            near(lo[2], 25.0, 1e-5, &format!("{label} z lo"));
            near(hi[2], 28.0, 1e-5, &format!("{label} z hi"));
            let pm = engine.build_within(&doc.reference_plane_query(pid).unwrap(), CPU).unwrap();
            near(pm.sketch_frame.unwrap().position[2], 25.0, 1e-6, &format!("{label} plane z"));
        } else if let Some(n) = check_norm {
            assert!(m.face_at(check_pt, n).is_some(), "{label}: expected face at {check_pt:?}");
        } else {
            // Chamfer blend face near edge_pt
            assert!(m.face_names.iter().enumerate().any(|(i, fnm)| {
                fnm.as_ref().is_some_and(|p| p.faces.iter().any(|f| f.role == "blend"))
                    && {
                        let d = m.face_info[i].middle;
                        ((d[0] - check_pt[0]).powi(2) + (d[1] - check_pt[1]).powi(2) + (d[2] - check_pt[2]).powi(2)).sqrt() < 2.0
                    }
            }), "{label}: expected blend face near {check_pt:?}");
        }
    }
}

/// Controls:
/// 1. Pick on a COPY: Delete still asks (naming the dependent), and removing the repeat alone
///    still fails with the exact sentence as on `main`.
/// 2. Unqualified pick under a PRESENT repeat: still fails with "is gone".
/// 3. Recessed pocket & hole Shell: after removing the repeat alone, Shell now reports its own
///    refusal ("Only the outermost face can be opened…"), NOT "is gone".
#[test]
fn controls_copy_unqualified_and_recessed_shell() {
    let mut engine = MeshEngine::new();

    // Control 1: Pick on a COPY still asks in Delete and still fails with exact sentence on removal.
    let copy_cases: &[(Original, RepeatSpec, Feature, &str, &str)] = &[
        (Original::Boss, RepeatSpec::Linear1D, Feature::Chamfer, "Chamfer 1", "Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement."),
        (Original::Boss, RepeatSpec::Linear2D, Feature::Hole, "Hole 1", "Hole 1: the end of Extrude 2 is gone. The saved pick needs a replacement."),
        (Original::Boss, RepeatSpec::Mirror, Feature::UpToFace, "Cut 1", "Up to Face: the end of Extrude 2 is gone. Pick a flat face and set End to Up to Face again."),
        (Original::Pocket, RepeatSpec::Circular, Feature::Fillet, "Fillet 1", "Fillet 1: edge at Extrude 1 end / Extrude 2 Line 2 is gone. The saved pick needs a replacement."),
        (Original::Hole, RepeatSpec::Linear1D, Feature::SketchExtrude, "Sketch 2", "Sketch 2: the floor of Hole 1 is gone. Pick a flat face."),
        (Original::WholeBody, RepeatSpec::Mirror, Feature::Shell, "Shell 1", "Shell 1: the end of Extrude 1 is gone. The saved pick needs a replacement."),
        (Original::WholeBody, RepeatSpec::Circular, Feature::Plane, "Plane 1", "Plane 1: the end of Extrude 1 is gone. Pick a flat face."),
    ];
    for &(orig, rep, feat, expected_dep, expected_err) in copy_cases {
        let ctx = format!("ctrl_copy/{orig:?}/{rep:?}/{feat:?}");
        let mut doc = Document::new();
        let g = make_original(&mut doc, &mut engine, orig);
        let rep_id = add_repeat(&mut doc, g.orig_id, orig, rep);
        let wide = orig == Original::BossWhole;
        let (c_edge, _) = rep.map_copy(g.edge_pt, [0., 0., 1.], wide);
        let (c_face, c_norm) = rep.map_copy(g.face_pt, g.face_normal, wide);
        let built = add_feature(&mut doc, &mut engine, rep_id, orig, feat, c_edge, c_face, c_norm);

        // Delete MUST still ask about the copy-dependent row!
        let plan = doc.delete_plan(&[rep_id], &HashSet::new()).unwrap();
        assert!(plan.asks(), "{ctx}: Delete must ask for a pick on a copy");
        let built_on_names: Vec<_> = plan.built_on.iter().map(|&id| doc.item(id).unwrap().name.as_str()).collect();
        assert!(built_on_names.contains(&expected_dep), "{ctx}: built_on={built_on_names:?}");
        assert_eq!(plan.alone_label(), Some(format!("Delete {} only", rep.row_name()).as_str()), "{ctx}");

        doc.delete_rows(&[rep_id], &HashSet::new()).unwrap();
        if feat == Feature::Plane {
            let err = engine.build_within(&doc.reference_plane_query(built.plane_id.unwrap()).unwrap(), CPU).unwrap_err();
            assert_eq!(err.message, expected_err, "{ctx}");
        } else {
            let hb = doc.build_history(built.root, &mut engine, &|| false).unwrap();
            let msgs: Vec<_> = hb.rows.values().filter_map(|r| r.reason()).collect();
            assert!(msgs.contains(&expected_err), "{ctx}: got {msgs:?}, expected {expected_err:?}");
        }
    }

    // Control 2: Unqualified pick under a PRESENT repeat still fails (symmetric guarantee; e.g.
    // an older file saved with an unqualified pick under a repeat — `wrap_body` itself now writes
    // `instance 0` per N-472 R(a), so restore the pre-repeat unqualified pick to test open/build).
    for (orig, rep, feat) in [
        (Original::Boss, RepeatSpec::Linear1D, Feature::Chamfer),
        (Original::WholeBody, RepeatSpec::Mirror, Feature::Hole),
        (Original::Hole, RepeatSpec::Circular, Feature::SketchExtrude),
    ] {
        let mut doc = Document::new();
        let g = make_original(&mut doc, &mut engine, orig);
        let built = add_feature(&mut doc, &mut engine, g.orig_id, orig, feat, g.edge_pt, g.face_pt, g.face_normal);
        let saved_unqual: Vec<(ItemId, Vec<Option<solid_engine::PickName>>)> = doc
            .items()
            .iter()
            .filter(|i| !i.pick_names.is_empty())
            .map(|i| (i.id, i.pick_names.clone()))
            .collect();
        doc.wrap_body(g.orig_id, |d| Some(add_repeat(d, g.orig_id, orig, rep))).unwrap();
        for (id, picks) in saved_unqual {
            doc.set_pick_names(id, picks);
        }
        let hb = doc.build_history(built.root, &mut engine, &|| false).unwrap();
        assert!(
            hb.rows.values().any(|r| r.reason().is_some_and(|m| m.contains("is gone"))),
            "unqualified pick under present repeat must still fail ({orig:?}/{rep:?}/{feat:?})"
        );
    }

    // Control 3: Recessed pocket & hole Shell now give Shell's own refusal after removing repeat alone.
    let expected_shell_refusal =
        "Only the outermost face can be opened. The picked plane is at 12.000 mm and the outermost is at 20.000 mm along its normal.";
    for orig in [Original::Pocket, Original::Hole] {
        for rep in RepeatSpec::ALL {
            let ctx = format!("recessed_shell/{orig:?}/{rep:?}");
            let mut doc = Document::new();
            let g = make_original(&mut doc, &mut engine, orig);
            let rep_id = add_repeat(&mut doc, g.orig_id, orig, rep);
            let built = add_feature(&mut doc, &mut engine, rep_id, orig, Feature::Shell, g.edge_pt, g.face_pt, g.face_normal);

            assert!(!doc.delete_plan(&[rep_id], &HashSet::new()).unwrap().asks(), "{ctx}");
            doc.delete_unasked(&[rep_id], &HashSet::new()).unwrap();

            let hb = doc.build_history(built.root, &mut engine, &|| false).unwrap();
            let reason = hb.rows[&built.root].reason().expect("shell refusal");
            assert_eq!(reason, expected_shell_refusal, "{ctx}");
        }
    }
}
