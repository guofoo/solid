//! Review EA, item 2: the engineer's class-table cells (law_s_class.rs on 061b59fc), made by the
//! engineer's own generator (make_repeat, edit_to_join, attach_reader, apply_later_step, copied
//! here so the same cells are made on the base), recorded row by row with no assertion.
//! Args: <tag> <shard> <shards> <out.tsv> <tmp-parent>
#[path = "../tests/support/temp_place.rs"]
mod temp_place;

use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, P3,
    LAST_ALLOWANCE,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternKind, PlaneFace, PlaneSupport,
    ReferencePlane,
};
use std::io::Write;
use std::sync::Arc;

const UP: P3 = [0., 0., 1.];
const RADIAL_OUT: f64 = 3.487543;

fn build_exact(d: &Document, root: ItemId) -> Result<Arc<Mesh>, String> {
    let mut eng = MeshEngine::new();
    let s = d.tagged_solid_of(root).ok_or("no solid")?;
    eng.build_within(&s, LAST_ALLOWANCE).map_err(|e| e.message)
}

fn feature_place(d: &Document, stock: ItemId, feat: ItemId) -> Result<P3, String> {
    let after = build_exact(d, feat)?;
    let before = build_exact(d, stock)?;
    let dv = after.volume - before.volume;
    if dv.abs() <= 1e-4 {
        return Err(format!("NOMAT dv={dv}"));
    }
    if !after.exact {
        return Err("NOT_EXACT".into());
    }
    Ok([0, 1, 2].map(|k| (after.volume * after.centre[k] - before.volume * before.centre[k]) / dv))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RepeatCase { BodyLinear, BodyCircular, BodyMirrorKeep, BodyMirrorNoKeep, FeatureLinear, FeatureMirrorKeep, RepeatOfRepeat }
const ALL_REPEATS: [RepeatCase; 7] = [RepeatCase::BodyLinear, RepeatCase::BodyCircular, RepeatCase::BodyMirrorKeep, RepeatCase::BodyMirrorNoKeep, RepeatCase::FeatureLinear, RepeatCase::FeatureMirrorKeep, RepeatCase::RepeatOfRepeat];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReaderCase { Centre, Offset, TwoEdges, RadialHole, SketchOnFace, ReferencePlane }
const ALL_READERS: [ReaderCase; 6] = [ReaderCase::Centre, ReaderCase::Offset, ReaderCase::TwoEdges, ReaderCase::RadialHole, ReaderCase::SketchOnFace, ReaderCase::ReferencePlane];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LaterKind { None, Cut, Union, Intersect, Hole, SketchHoles, RadialHole, HoleToNext, Fillet, Chamfer, Shell, Rib, ExtrudeUntil }
const ALL_LATER_KINDS: [LaterKind; 13] = [LaterKind::None, LaterKind::Cut, LaterKind::Union, LaterKind::Intersect, LaterKind::Hole, LaterKind::SketchHoles, LaterKind::RadialHole, LaterKind::HoleToNext, LaterKind::Fillet, LaterKind::Chamfer, LaterKind::Shell, LaterKind::Rib, LaterKind::ExtrudeUntil];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LaterSite { OnPickedCopy, OnOtherCopy, OnJoin, ThroughBoth }
const ALL_SITES: [LaterSite; 4] = [LaterSite::OnPickedCopy, LaterSite::OnOtherCopy, LaterSite::OnJoin, LaterSite::ThroughBoth];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DocState { MadeApart, EditedJoin, Undo, Redo, Reopened }
const ALL_STATES: [DocState; 5] = [DocState::MadeApart, DocState::EditedJoin, DocState::Undo, DocState::Redo, DocState::Reopened];

fn add_box_sketch(d: &mut Document, center: [f64; 2], size: [f64; 2], z: f64) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(s, Outline::Rect { center, size }).unwrap();
    s
}
fn add_circle_sketch(d: &mut Document, center: [f64; 2], radius: f64, z: f64) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(s, Outline::Circle { center, radius }).unwrap();
    s
}

fn make_repeat(rep: RepeatCase, round: bool) -> (Document, ItemId, P3, P3) {
    let mut d = Document::new();
    match rep {
        RepeatCase::BodyLinear => {
            let s = if round { add_circle_sketch(&mut d, [0., 0.], 5., 0.) } else { add_box_sketch(&mut d, [0., 0.], [10., 10.], 0.) };
            let b = d.extrude(s, 10.).unwrap();
            let r = if round {
                d.pattern(b, PatternKind::Linear { axis: Axis::Z, spacing: 15., count: 2 }).unwrap()
            } else {
                d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap()
            };
            let apart = if round { [0., 0., 25.] } else { [15., 0., 10.] };
            let join = if round { [0., 0., 20.] } else { [10., 0., 10.] };
            (d, r, apart, join)
        }
        RepeatCase::BodyCircular => {
            let s = if round { add_circle_sketch(&mut d, [12., 0.], 5., 0.) } else { add_box_sketch(&mut d, [12., 0.], [10., 10.], 0.) };
            let b = d.extrude(s, 10.).unwrap();
            let r = d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 4 }).unwrap();
            (d, r, [0., 12., 10.], [0., 5., 10.])
        }
        RepeatCase::BodyMirrorKeep | RepeatCase::BodyMirrorNoKeep => {
            let keep = rep == RepeatCase::BodyMirrorKeep;
            let s = if round { add_circle_sketch(&mut d, [0., 0.], 5., 0.) } else { add_box_sketch(&mut d, [0., 0.], [10., 10.], 0.) };
            let b = d.extrude(s, 10.).unwrap();
            let r = if round { d.mirror_with_mode(b, Plane3::Xy, 12.5, keep, true).unwrap() } else { d.mirror_with_mode(b, Plane3::Yz, 7.5, keep, true).unwrap() };
            let apart = if round { [0., 0., 25.] } else { [15., 0., 10.] };
            let join = if round { [0., 0., 20.] } else { [10., 0., 10.] };
            (d, r, apart, join)
        }
        RepeatCase::FeatureLinear => {
            let ps = add_box_sketch(&mut d, [10., 0.], [40., 24.], 0.);
            let plate = d.extrude(ps, 4.).unwrap();
            let bs = if round { add_circle_sketch(&mut d, [0., 0.], 5., 4.) } else { add_box_sketch(&mut d, [0., 0.], [10., 10.], 4.) };
            let boss = d.extrude_on_body(CombineMode::Union, plate, bs, 10.).unwrap().0;
            let r = d.pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
            if d.item(r).unwrap().kind.whole_body() == Some(true) {
                assert!(d.set_whole_body(r, false));
            }
            let join = if round { [8., 0., 14.] } else { [10., 0., 14.] };
            (d, r, [15., 0., 14.], join)
        }
        RepeatCase::FeatureMirrorKeep => {
            let ps = add_box_sketch(&mut d, [10., 0.], [40., 24.], 0.);
            let plate = d.extrude(ps, 4.).unwrap();
            let bs = if round { add_circle_sketch(&mut d, [0., 0.], 5., 4.) } else { add_box_sketch(&mut d, [0., 0.], [10., 10.], 4.) };
            let boss = d.extrude_on_body(CombineMode::Union, plate, bs, 10.).unwrap().0;
            let r = d.mirror_with_mode(boss, Plane3::Yz, 7.5, true, false).unwrap();
            let join = if round { [8., 0., 14.] } else { [10., 0., 14.] };
            (d, r, [15., 0., 14.], join)
        }
        RepeatCase::RepeatOfRepeat => {
            let s = if round { add_circle_sketch(&mut d, [0., 0.], 5., 0.) } else { add_box_sketch(&mut d, [0., 0.], [10., 10.], 0.) };
            let b = d.extrude(s, 10.).unwrap();
            let inner = if round {
                d.pattern(b, PatternKind::Linear { axis: Axis::Z, spacing: 15., count: 2 }).unwrap()
            } else {
                d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap()
            };
            let outer = d.pattern(inner, PatternKind::Linear { axis: Axis::Y, spacing: 15., count: 2 }).unwrap();
            let apart = if round { [0., 15., 25.] } else { [15., 15., 10.] };
            let join = if round { [0., 15., 20.] } else { [10., 15., 10.] };
            (d, outer, apart, join)
        }
    }
}

fn edit_to_join(d: &mut Document, rep: RepeatCase, r: ItemId, round: bool) -> bool {
    match rep {
        RepeatCase::BodyLinear => {
            let p = if round { PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 } } else { PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 } };
            d.set_pattern(r, p)
        }
        RepeatCase::BodyCircular => {
            let sk = d.items().iter().find(|i| matches!(i.kind, Kind::Sketch(_))).unwrap().id;
            d.set_position(sk, [-7., 0., 0.]);
            true
        }
        RepeatCase::BodyMirrorKeep | RepeatCase::BodyMirrorNoKeep => {
            if round { d.set_mirror(r, Plane3::Xy, 10., true) } else { d.set_mirror(r, Plane3::Yz, 5., true) }
        }
        RepeatCase::FeatureLinear => {
            let sp = if round { 8. } else { 10. };
            d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 })
        }
        RepeatCase::FeatureMirrorKeep => {
            let off = if round { 4. } else { 5. };
            d.set_mirror(r, Plane3::Yz, off, true)
        }
        RepeatCase::RepeatOfRepeat => {
            let inner = d.inputs_of(r)[0].id;
            let p = if round { PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 } } else { PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 } };
            d.set_pattern(inner, p)
        }
    }
}

fn attach_reader(d: &mut Document, stock: ItemId, reader: ReaderCase, cap_apart: P3, cap_join: P3, round_radial_dir: P3) -> Result<(ItemId, P3, P3), &'static str> {
    let m = build_exact(d, stock).map_err(|_| "stock failed")?;
    let id_mat = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    match reader {
        ReaderCase::Centre => {
            let fi = m.face_at(cap_apart, UP).ok_or("no cap face")?;
            let (at, name) = m.anchored_hole_entry(m.face_name(fi as usize).ok_or("unnamed cap")?, FacePick { point: cap_apart, normal: UP }).ok_or("anchor failed")?;
            let h = d.hole(stock, 2., Some(2.), at).unwrap();
            let (at, centre) = HolePlacement::new(&m, id_mat, at, Some(&name)).ok_or("no placement")?.centred().map_err(|_| "centred failed")?;
            d.set_hole_pick(h, at);
            d.set_pick_names(h, vec![Some(centre)]);
            Ok((h, [cap_apart[0], cap_apart[1], cap_apart[2] - 1.], [cap_join[0], cap_join[1], cap_join[2] - 1.]))
        }
        ReaderCase::Offset => {
            let pt = [cap_apart[0] + 1., cap_apart[1] + 1., cap_apart[2]];
            let fi = m.face_at(pt, UP).ok_or("no cap face")?;
            let mut name = m.face_name(fi as usize).ok_or("unnamed cap")?.clone();
            let (at, anchored) = m.anchored_hole_entry(&name, FacePick { point: pt, normal: UP }).ok_or("anchor failed")?;
            name = anchored;
            name.set_offset([1., 1.]);
            let h = d.hole(stock, 2., Some(2.), at).unwrap();
            d.set_pick_names(h, vec![Some(name)]);
            let apart_p = feature_place(d, stock, h).map_err(|_| "offset apart failed")?;
            let delta = [cap_join[0] - cap_apart[0], cap_join[1] - cap_apart[1], cap_join[2] - cap_apart[2]];
            Ok((h, apart_p, [apart_p[0] + delta[0], apart_p[1] + delta[1], apart_p[2] + delta[2]]))
        }
        ReaderCase::TwoEdges => {
            let fi = m.face_at(cap_apart, UP).ok_or("no cap face")?;
            let (at, name) = m.anchored_hole_entry(m.face_name(fi as usize).ok_or("unnamed cap")?, FacePick { point: cap_apart, normal: UP }).ok_or("anchor failed")?;
            let grid = HolePlacement::new(&m, id_mat, at, Some(&name)).ok_or("no placement")?;
            let e1_pt = [cap_apart[0], cap_apart[1] - 5., cap_apart[2]];
            let e2_pt = [cap_apart[0] - 5., cap_apart[1], cap_apart[2]];
            let e1 = m.edge_at(e1_pt).ok_or("no edge 1")?;
            let e2 = m.edge_at(e2_pt).ok_or("no edge 2")?;
            let n1 = grid.edge_at(e1 as usize, e1_pt).map_err(|_| "edge 1 invalid")?;
            let n2 = grid.edge_at(e2 as usize, e2_pt).map_err(|_| "edge 2 invalid")?;
            let (at, names) = grid.from_edges(&[n1, n2]).map_err(|_| "from_edges failed")?;
            let h = d.hole(stock, 2., Some(2.), at).unwrap();
            d.set_pick_names(h, names);
            let apart_p = feature_place(d, stock, h).map_err(|_| "two-edges apart failed")?;
            let delta = [cap_join[0] - cap_apart[0], cap_join[1] - cap_apart[1], cap_join[2] - cap_apart[2]];
            Ok((h, apart_p, [apart_p[0] + delta[0], apart_p[1] + delta[1], apart_p[2] + delta[2]]))
        }
        ReaderCase::RadialHole => {
            let z_mid = cap_apart[2] - 5.;
            let pt = [cap_apart[0] + 5. * round_radial_dir[0], cap_apart[1] + 5. * round_radial_dir[1], z_mid];
            let fi = m.face_at(pt, round_radial_dir).ok_or("no cylinder face")?;
            let mut pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(fi), point: pt, normal: round_radial_dir }).map_err(|_| "cylinder pick err")?.ok_or("not cylinder")?;
            pick.location.from_end = 5.;
            pick.location.upper = false;
            let h = d.hole_on_cylinder(stock, pick, 2.).unwrap();
            assert!(d.set_hole(h, 2., Some(3.)));
            let apart_p = [cap_apart[0] + RADIAL_OUT * round_radial_dir[0], cap_apart[1] + RADIAL_OUT * round_radial_dir[1], cap_apart[2] - 5.];
            let join_p = [cap_join[0] + RADIAL_OUT * round_radial_dir[0], cap_join[1] + RADIAL_OUT * round_radial_dir[1], cap_join[2] - 5.];
            Ok((h, apart_p, join_p))
        }
        ReaderCase::SketchOnFace => {
            let fi = m.face_at(cap_apart, UP).ok_or("no cap face")?;
            let (name, grid, plane) = m.sketch_support(fi as usize).ok_or("no sketch support")?;
            let frame = m.resolve_sketch_plane(&name, &grid, plane).map_err(|_| "plane err")?;
            let (u, v, _) = frame.axes();
            let center = [u, v].map(|a| (0..3).map(|k| a[k] * (cap_apart[k] - frame.position[k])).sum());
            let sk = d.add_sketch(plane);
            d.attach_sketch(sk, stock, name, grid, plane, (frame.position, frame.rotation)).map_err(|_| "attach err")?;
            d.try_sketch_add(sk, Outline::Rect { center, size: [2., 2.] }).unwrap();
            let boss = d.extrude_on_body(CombineMode::Union, stock, sk, 2.).unwrap().0;
            Ok((boss, [cap_apart[0], cap_apart[1], cap_apart[2] + 1.], [cap_join[0], cap_join[1], cap_join[2] + 1.]))
        }
        ReaderCase::ReferencePlane => {
            let fi = m.face_at(cap_apart, UP).ok_or("no cap face")?;
            let (name, grid, plane) = m.sketch_support(fi as usize).ok_or("no sketch support")?;
            let rplane = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: stock, grid, plane }), offset: 0. }, vec![name]).map_err(|_| "ref plane err")?;
            let sk = d.add_sketch_on_plane(rplane).ok_or("sketch on ref plane err")?;
            let frame = m.resolve_sketch_plane(&d.item(rplane).unwrap().pick_names[0].clone().unwrap(), &grid, plane).map_err(|_| "ref frame err")?;
            let (u, v, _) = frame.axes();
            let center = [u, v].map(|a| (0..3).map(|k| a[k] * (cap_apart[k] - frame.position[k])).sum());
            d.try_sketch_add(sk, Outline::Rect { center, size: [2., 2.] }).unwrap();
            let boss = d.extrude_on_body(CombineMode::Union, stock, sk, 2.).unwrap().0;
            Ok((boss, [cap_apart[0], cap_apart[1], cap_apart[2] + 1.], [cap_join[0], cap_join[1], cap_join[2] + 1.]))
        }
    }
}

fn apply_later_step(d: &mut Document, rep_item: ItemId, later: LaterKind, site: LaterSite) -> Result<ItemId, &'static str> {
    let (cx, size_x) = match site {
        LaterSite::OnPickedCopy => (12.5, 2.),
        LaterSite::OnOtherCopy => (-2.5, 2.),
        LaterSite::OnJoin => return match later {
            LaterKind::Fillet | LaterKind::Chamfer | LaterKind::Cut | LaterKind::Union => Err("join edge/face does not exist while copies are apart"),
            _ => Err("site OnJoin requires already-joined copies"),
        },
        LaterSite::ThroughBoth => (5., 34.),
    };
    match later {
        LaterKind::None => Ok(rep_item),
        LaterKind::Cut => {
            let cs = add_box_sketch(d, [cx, -4.75], [size_x, 2.5], 8.);
            Ok(d.extrude_on_body(CombineMode::Cut, rep_item, cs, 3.).unwrap().0)
        }
        LaterKind::Union => {
            let bs = add_box_sketch(d, [cx, -3.5], [size_x, 2.], 10.);
            Ok(d.extrude_on_body(CombineMode::Union, rep_item, bs, 2.).unwrap().0)
        }
        LaterKind::Intersect => {
            if site != LaterSite::ThroughBoth { return Err("Intersect on only one copy removes the other copy"); }
            let is = add_box_sketch(d, [5., 0.5], [40., 9.], -1.);
            let tool = d.extrude(is, 12.).unwrap();
            Ok(d.combine(CombineMode::Intersect, &[rep_item, tool]).unwrap())
        }
        LaterKind::Hole => {
            let m = build_exact(d, rep_item).map_err(|_| "base failed")?;
            let pt = match site { LaterSite::OnPickedCopy => [13., -3., 10.], LaterSite::OnOtherCopy => [-2., 0., 10.], LaterSite::ThroughBoth => [-5., -3., 5.], LaterSite::OnJoin => unreachable!() };
            let n = if site == LaterSite::ThroughBoth { [-1., 0., 0.] } else { UP };
            let fi = m.face_at(pt, n).ok_or("no hole entry face")?;
            let (_, name) = m.anchored_hole_entry(m.face_name(fi as usize).ok_or("unnamed")?, FacePick { point: pt, normal: n }).ok_or("anchor err")?;
            let depth = if site == LaterSite::ThroughBoth { None } else { Some(2.) };
            let h = d.hole(rep_item, 2., depth, FacePick { point: pt, normal: n }).unwrap();
            d.set_pick_names(h, vec![Some(name)]);
            Ok(h)
        }
        LaterKind::SketchHoles => {
            let sk = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
            match site {
                LaterSite::OnPickedCopy => { d.sketch_add_point(sk, [13., -3.], &[]).unwrap(); }
                LaterSite::OnOtherCopy => { d.sketch_add_point(sk, [-2., 0.], &[]).unwrap(); }
                LaterSite::ThroughBoth => { d.sketch_add_point(sk, [-2., -3.], &[]).unwrap(); d.sketch_add_point(sk, [13., -3.], &[]).unwrap(); }
                LaterSite::OnJoin => unreachable!(),
            }
            Ok(d.hole_at_sketch_points(rep_item, sk, Default::default(), 2., Some(2.)).unwrap())
        }
        LaterKind::RadialHole => Err("RadialHole requires a cylindrical stock face"),
        LaterKind::HoleToNext => {
            if site == LaterSite::ThroughBoth { return Err("HoleToNext stops at the first wall"); }
            let slot_sk = d.add_sketch_placed(Plane::Xz, [0., -6., 0.], [0.; 3]).unwrap();
            d.try_sketch_add(slot_sk, Outline::Rect { center: [5., -4.5], size: [34., 3.] }).unwrap();
            let slotted = d.extrude_on_body(CombineMode::Cut, rep_item, slot_sk, 12.).unwrap().0;
            let m = build_exact(d, slotted).map_err(|_| "base failed")?;
            let pt = if site == LaterSite::OnPickedCopy { [13., -3., 10.] } else { [-2., 0., 10.] };
            let fi = m.face_at(pt, UP).ok_or("no face")?;
            let (_, name) = m.anchored_hole_entry(m.face_name(fi as usize).ok_or("unnamed")?, FacePick { point: pt, normal: UP }).ok_or("anchor err")?;
            let h = d.hole(slotted, 2., None, FacePick { point: pt, normal: UP }).unwrap();
            d.set_pick_names(h, vec![Some(name)]);
            assert!(d.set_hole_to_next(h, true));
            Ok(h)
        }
        LaterKind::Fillet | LaterKind::Chamfer => {
            let m = build_exact(d, rep_item).map_err(|_| "base failed")?;
            let edge_pts: Vec<P3> = match site { LaterSite::OnPickedCopy => vec![[20., 5., 5.]], LaterSite::OnOtherCopy => vec![[-5., 5., 5.]], LaterSite::ThroughBoth => vec![[-5., 5., 5.], [20., 5., 5.]], LaterSite::OnJoin => unreachable!() };
            let mut names = Vec::new();
            for &ep in &edge_pts {
                let ei = m.edge_at(ep).ok_or("no edge")?;
                names.push(Some(m.edge_name(ei as usize).ok_or("unnamed edge")?));
            }
            let f = if later == LaterKind::Fillet { d.fillet(rep_item, 0.5, edge_pts).unwrap() } else { d.chamfer(rep_item, 0.5, edge_pts).unwrap() };
            d.set_pick_names(f, names);
            Ok(f)
        }
        LaterKind::Shell => {
            if site != LaterSite::OnOtherCopy { return Err("Shell on two apart bodies requires opening a shared/outermost face without splitting cap"); }
            let m = build_exact(d, rep_item).map_err(|_| "base failed")?;
            let pt = [-5., 0., 5.];
            let n = [-1., 0., 0.];
            let fi = m.face_at(pt, n).ok_or("no outer face")?;
            let name = m.face_name(fi as usize).ok_or("unnamed")?.clone();
            let sh = d.shell(rep_item, 1., Some(FacePick { point: pt, normal: n })).unwrap();
            d.set_pick_names(sh, vec![Some(name)]);
            Ok(sh)
        }
        LaterKind::Rib => Err("Rib requires an L-wall pocket"),
        LaterKind::ExtrudeUntil => {
            let cs = add_box_sketch(d, [cx, -4.75], [size_x, 2.5], 10.);
            let c = d.extrude_on_body(CombineMode::Cut, rep_item, cs, -3.).unwrap().0;
            d.set_extrusion_end(c, ExtrusionEnd::ThroughAll, None).unwrap();
            Ok(c)
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Part { OrdRR, OrdLS, Full }

struct Cell { part: Part, rep: RepeatCase, reader: ReaderCase, later: LaterKind, site: LaterSite }

fn cells() -> Vec<Cell> {
    let mut v = Vec::new();
    for rep in ALL_REPEATS { for reader in ALL_READERS { v.push(Cell { part: Part::OrdRR, rep, reader, later: LaterKind::None, site: LaterSite::OnPickedCopy }); } }
    for later in ALL_LATER_KINDS { for site in ALL_SITES { v.push(Cell { part: Part::OrdLS, rep: RepeatCase::BodyLinear, reader: ReaderCase::Centre, later, site }); } }
    // The full table, as the engineer's loop makes it (duplicates with later=None are made once here).
    for rep in ALL_REPEATS { for reader in ALL_READERS { for later in ALL_LATER_KINDS { for site in ALL_SITES {
        if rep != RepeatCase::BodyLinear && later != LaterKind::None { continue; }
        if later == LaterKind::None && site != LaterSite::OnPickedCopy { continue; }
        v.push(Cell { part: Part::Full, rep, reader, later, site });
    } } } }
    v
}

fn fmt(p: P3) -> String { format!("{:.9},{:.9},{:.9}", p[0], p[1], p[2]) }

fn run_cell(c: &Cell, tmp: &std::path::Path) -> Vec<String> {
    let part = match c.part { Part::OrdRR => "ordRR", Part::OrdLS => "ordLS", Part::Full => "full" };
    let label = format!("{part}\t{:?}\t{:?}\t{:?}\t{:?}", c.rep, c.reader, c.later, c.site);
    let round = c.reader == ReaderCase::RadialHole;
    let (mut d, r, apart, join) = make_repeat(c.rep, round);
    let radial_dir = if c.rep == RepeatCase::BodyCircular { [0., 1., 0.] } else { [1., 0., 0.] };
    let (stock, feat, hand_apart, hand_join, may_fail);
    match c.part {
        Part::OrdRR => {
            match attach_reader(&mut d, r, c.reader, apart, join, radial_dir) {
                Err(why) => return vec![format!("{label}\t-\tSKIP\t\t\t\t{why}")],
                Ok((f, ha, hj)) => { stock = r; feat = f; hand_apart = ha; hand_join = hj; }
            }
            may_fail = matches!((c.rep, c.reader), (RepeatCase::BodyCircular, ReaderCase::TwoEdges) | (RepeatCase::FeatureLinear | RepeatCase::FeatureMirrorKeep, ReaderCase::RadialHole) | (RepeatCase::BodyCircular, ReaderCase::RadialHole));
        }
        Part::OrdLS => {
            let st = match apply_later_step(&mut d, r, c.later, c.site) { Err(why) => return vec![format!("{label}\t-\tSKIP\t\t\t\t{why}")], Ok(s) => s };
            let m = match build_exact(&d, st) { Ok(m) => m, Err(e) => return vec![format!("{label}\t-\tSETUP_FAIL\t\t\t\tstock: {e}")] };
            let Some(fi) = m.face_at(apart, UP) else { return vec![format!("{label}\t-\tSETUP_FAIL\t\t\t\tno face")] };
            let Some((at, name)) = m.anchored_hole_entry(m.face_name(fi as usize).unwrap(), FacePick { point: apart, normal: UP }) else { return vec![format!("{label}\t-\tSETUP_FAIL\t\t\t\tanchor")] };
            let h = d.hole(st, 2., Some(2.), at).unwrap();
            let id_mat = solid_engine::placement_matrix([0.; 3], [0.; 3]);
            let (at, centre) = match HolePlacement::new(&m, id_mat, at, Some(&name)).map(|g| g.centred()) { Some(Ok(x)) => x, _ => return vec![format!("{label}\t-\tSETUP_FAIL\t\t\t\tcentred")] };
            d.set_hole_pick(h, at);
            d.set_pick_names(h, vec![Some(centre)]);
            let ha = match feature_place(&d, st, h) { Ok(p) => p, Err(e) => return vec![format!("{label}\t-\tSETUP_FAIL\t\t\t\tapart: {e}")] };
            let mut hj = match c.later {
                LaterKind::Cut | LaterKind::Union | LaterKind::ExtrudeUntil if c.site == LaterSite::OnPickedCopy => [join[0], 0., join[2] - 1.],
                LaterKind::Intersect => [join[0], 0.5, join[2] - 1.],
                _ => [join[0], ha[1], join[2] - 1.],
            };
            let mut ha2 = ha;
            if c.later == LaterKind::Shell { ha2 = [apart[0], apart[1], 9.5]; hj = [join[0], join[1], 9.5]; }
            stock = st; feat = h; hand_apart = ha2; hand_join = hj;
            may_fail = (c.later == LaterKind::Shell && c.site == LaterSite::OnOtherCopy) || (matches!(c.later, LaterKind::Fillet | LaterKind::Chamfer) && matches!(c.site, LaterSite::OnPickedCopy | LaterSite::ThroughBoth));
        }
        Part::Full => {
            let st = if c.later == LaterKind::None { r } else if round { return vec![format!("{label}\t-\tSKIP\t\t\t\tround reader with a later step (skipped, unnamed in the engineer's count)")] } else {
                match apply_later_step(&mut d, r, c.later, c.site) { Ok(s) => s, Err(why) => return vec![format!("{label}\t-\tSKIP\t\t\t\t{why}")] }
            };
            let (f, mut ha, mut hj) = match attach_reader(&mut d, st, c.reader, apart, join, radial_dir) { Ok(x) => x, Err(why) => return vec![format!("{label}\t-\tSKIP\t\t\t\tattach_reader: {why}")] };
            if c.later != LaterKind::None && c.reader == ReaderCase::Centre {
                ha = match feature_place(&d, st, f) { Ok(p) => p, Err(e) => return vec![format!("{label}\t-\tSETUP_FAIL\t\t\t\tapart: {e}")] };
                hj = [ha[0] + (join[0] - apart[0]), ha[1] + (join[1] - apart[1]), ha[2] + (join[2] - apart[2])];
            }
            stock = st; feat = f; hand_apart = ha; hand_join = hj;
            may_fail = matches!(c.later, LaterKind::Shell | LaterKind::Intersect) || (matches!(c.later, LaterKind::Fillet | LaterKind::Chamfer) && matches!(c.site, LaterSite::OnPickedCopy | LaterSite::ThroughBoth)) || matches!(c.rep, RepeatCase::BodyCircular | RepeatCase::FeatureLinear | RepeatCase::FeatureMirrorKeep);
        }
    }
    let place = temp_place::TempPlace::inside(tmp, "ea-class");
    let mut rows = Vec::new();
    for state in ALL_STATES {
        let (got, hand) = match state {
            DocState::MadeApart => (feature_place(&d, stock, feat), hand_apart),
            DocState::EditedJoin => {
                if !edit_to_join(&mut d, c.rep, r, round) { rows.push(format!("{label}\t{state:?}\tEDIT_REFUSED\t\t\t{may_fail}\t")); break; }
                (feature_place(&d, stock, feat), hand_join)
            }
            DocState::Undo => { if !d.undo() { rows.push(format!("{label}\t{state:?}\tUNDO_REFUSED\t\t\t{may_fail}\t")); break; } (feature_place(&d, stock, feat), hand_apart) }
            DocState::Redo => { if !d.redo() { rows.push(format!("{label}\t{state:?}\tREDO_REFUSED\t\t\t{may_fail}\t")); break; } (feature_place(&d, stock, feat), hand_join) }
            DocState::Reopened => {
                let path = place.join("state.solid");
                d.save(&path).unwrap();
                let re = Document::open(&path).unwrap();
                (feature_place(&re, stock, feat), hand_join)
            }
        };
        match got {
            Ok(p) => {
                let dd = (0..3).map(|k| (p[k] - hand[k]).powi(2)).sum::<f64>().sqrt();
                let cls = if dd < 2e-3 { "AT_HAND" } else { "ELSEWHERE" };
                rows.push(format!("{label}\t{state:?}\t{cls}\t{}\t{}\t{may_fail}\td={dd:.3e}", fmt(p), fmt(hand)));
            }
            Err(e) => {
                let cls = if e.contains(" is gone.") || e.contains(" has split.") { "MAINWORDS" } else { "FAIL_OTHER" };
                rows.push(format!("{label}\t{state:?}\t{cls}\t\t{}\t{may_fail}\t{}", fmt(hand), e.replace(['\n', '\t'], " ")));
            }
        }
    }
    rows
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let tag = &a[1];
    let shard: usize = a[2].parse().unwrap();
    let shards: usize = a[3].parse().unwrap();
    let mut out = std::fs::File::create(&a[4]).unwrap();
    let tmp = std::path::PathBuf::from(&a[5]);
    std::panic::set_hook(Box::new(|_| {}));
    for (i, c) in cells().iter().enumerate() {
        if i % shards != shard { continue; }
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_cell(c, &tmp)));
        let rows = match res {
            Ok(r) => r,
            Err(e) => {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                let part = match c.part { Part::OrdRR => "ordRR", Part::OrdLS => "ordLS", Part::Full => "full" };
                vec![format!("{part}\t{:?}\t{:?}\t{:?}\t{:?}\t-\tPANIC\t\t\t\t{}", c.rep, c.reader, c.later, c.site, msg.replace(['\n', '\t'], " "))]
            }
        };
        for r in rows { writeln!(out, "{i}\t{tag}\t{r}").unwrap(); }
        out.flush().unwrap();
    }
}
