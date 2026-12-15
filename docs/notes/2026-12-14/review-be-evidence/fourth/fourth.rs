//! A name this build gives to a face or an edge that came from a Loft, however that face came into
//! the body, is read back from the file it was saved in (decision N-341, review BE's second read
//! of `loftnames1`): the reader knows an old Loft name by what the old forms share (no parent is
//! a "section"), not by the shape of this build's names.
//!
//! The ways a Loft's face arrives in a body are taken from what adds a parent to a name in the
//! engine (`Origins::instance`, called by the whole-body Linear and Circular Pattern and Mirror
//! and by the repeats of features): directly; a copy by Linear Pattern, left separate and joined;
//! by Circular Pattern; by Mirror, separate and joined; a copy of a copy (a Mirror of a Linear
//! Pattern); and a copy of a feature (a Loft joined to a block, the join repeated as a feature).
//! A Combine adds no parent to a name: its operands' faces keep their own names, the case
//! "directly". The Hole's own copies (`hole_instances`) carry no Loft face.
//!
//! 1. The law as a test: for each way's body, every face and every edge that has a name, written
//!    into a document as a pick's name (the edges on a Fillet, the faces on a Shell), saved and
//!    read: each name is there and equal, the re-save byte for byte, nothing said.
//! 2. The table: every kind of reference that can end at a Loft's face (the ten of
//!    `loftsides.rs` and `loft-start`'s stored end at a Loft's side) made on each way's copy of
//!    an unsymmetrical Loft, the Loft or its copying feature moved, saved, reopened: the same
//!    faces where they were, the second save byte for byte the first, nothing said on opening.
//! 3. Review BE's regression of its second read (`corners.rs`, at its end), as it was written,
//!    its files in a place of its own.
use solid_engine::{Constraint, Engine, FacePick, HolePlacement, Mesh, MeshEngine, Outline, PickName, Plane, ProjectedCurve};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::sync::Arc;

#[path = "support/temp_place.rs"]
mod temp_place;

fn build(d: &Document, id: ItemId) -> Arc<Mesh> { MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap() }
fn rect(c: [f64; 2], w: f64, h: f64) -> Outline { Outline::Rect { center: c, size: [w, h] } }

fn sketch(d: &mut Document, z: f64, o: Outline) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(s, o).unwrap();
    s
}

/// The ways a Loft's face arrives in a body (see the head of this file).
const WAYS: [&str; 8] = ["directly", "a Linear Pattern's copy, separate", "a Linear Pattern's copy, joined",
    "a Circular Pattern's copy", "a Mirror's image, separate", "a Mirror's image, joined", "a copy of a copy",
    "a copy of a feature"];

/// A way's body: the body, the Loft, its first section, what the table moves, and where a point
/// and a direction of the Loft as drawn are in the copy the references are made on.
struct Way {
    body: ItemId,
    loft: ItemId,
    move_it: ItemId,
    at: Box<dyn Fn([f64; 3]) -> [f64; 3]>,
    dir: Box<dyn Fn([f64; 3]) -> [f64; 3]>,
    /// Which side (+1 for +x, -1 for -x of the Loft as drawn) of the copy faces away from the
    /// rest of the body, the body's outermost along its normal (a Shell opens no other).
    out: f64,
}

/// A Loft 20 x 14 to 10 x 8, 20 high, its top centred at [2, 1] (unsymmetrical in x and y:
/// by hand 20/6 (280 + 4 * 165 + 80) = 3400 mm3), brought into a body by `way`.
fn way(d: &mut Document, way: &str) -> Way {
    let a = sketch(d, 0., rect([0.; 2], 20., 14.));
    let b = sketch(d, 20., rect([2., 1.], 10., 8.));
    let l = d.loft(&[a, b]).unwrap();
    assert!((build(d, l).volume - 3400.).abs() < 1e-6);
    let shift = |dx: f64| -> Box<dyn Fn([f64; 3]) -> [f64; 3]> { Box::new(move |p| [p[0] + dx, p[1], p[2]]) };
    let mirror = |c: f64| -> Box<dyn Fn([f64; 3]) -> [f64; 3]> { Box::new(move |p| [2. * c - p[0], p[1], p[2]]) };
    let same: Box<dyn Fn([f64; 3]) -> [f64; 3]> = Box::new(|n| n);
    let flip: Box<dyn Fn([f64; 3]) -> [f64; 3]> = Box::new(|n| [-n[0], n[1], n[2]]);
    let linear = |d: &mut Document, body, spacing| d.pattern(body, PatternKind::Linear { axis: Axis::X, spacing, count: 2 }).unwrap();
    let w = |body, move_it, at, dir, out| Way { body, loft: l, move_it, at, dir, out };
    match way {
        "directly" => w(l, l, shift(0.), same, 1.),
        "a Linear Pattern's copy, separate" => { let p = linear(d, l, 30.); w(p, p, shift(30.), same, 1.) }
        "a Linear Pattern's copy, joined" => { let p = linear(d, l, 12.); w(p, p, shift(12.), same, 1.) }
        "a Circular Pattern's copy" => {
            // 90 degrees about the z axis through [30, 0]: (x, y) to (30 - y, x - 30).
            let p = d.pattern(l, PatternKind::Circular { axis: Axis::Z, center: [30., 0., 0.], angle: 90., count: 2 }).unwrap();
            w(p, p, Box::new(|p| [30. - p[1], p[0] - 30., p[2]]), Box::new(|n| [-n[1], n[0], n[2]]), -1.)
        }
        "a Mirror's image, separate" => { let m = d.mirror(l, solid_engine::Plane3::Yz, 15., true).unwrap(); w(m, m, mirror(15.), flip, -1.) }
        "a Mirror's image, joined" => { let m = d.mirror(l, solid_engine::Plane3::Yz, 8., true).unwrap(); w(m, m, mirror(8.), flip, -1.) }
        "a copy of a copy" => {
            // The image, in a plane at x = 50, of the Linear Pattern's first copy (its seed, which
            // the pattern also names as its copy): 100 - x, the body's outermost copy.
            let p = linear(d, l, 30.);
            let m = d.mirror(p, solid_engine::Plane3::Yz, 50., true).unwrap();
            w(m, m, Box::new(|p| [100. - p[0], p[1], p[2]]), flip, -1.)
        }
        "a copy of a feature" => {
            let s = sketch(d, -5., rect([13., 1.], 50., 24.));
            let block = d.extrude(s, 5.).unwrap();
            let c = d.combine_at(CombineMode::Union, &[block, l]).unwrap();
            let p = linear(d, c, 30.);
            assert!(d.set_whole_body(p, false), "the join repeated as a feature");
            w(p, p, shift(30.), same, 1.)
        }
        _ => unreachable!(),
    }
}

/// The history of `root`: its volume, the middles of its faces (where it stands), the rows that
/// failed and why, and how many stored ends are said to be elsewhere.
fn state(d: &Document, root: ItemId) -> (Option<f64>, Vec<String>, Vec<String>, usize) {
    let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    let mut why: Vec<String> = h.rows.iter().filter_map(|(id, r)| r.reason().map(|s| format!("{}: {s}", d.item(*id).unwrap().name))).collect();
    why.sort();
    let Some(m) = h.rows[&root].mesh.as_ref() else { return (None, vec![], why, 0) };
    let mut at: Vec<String> = m.face_info.iter().map(|f| format!("{:.3} {:.3} {:.3}", f.middle[0] + 0., f.middle[1] + 0., f.middle[2] + 0.)).collect();
    at.sort();
    let unheld = h.rows.values().flat_map(|r| r.mesh.iter().map(|m| m.unheld_ends.len())).sum();
    (Some(m.volume), at, why, unheld)
}

/// N-341 (2): every name this build gives to a face or an edge of each way's body, written into
/// a document as a pick's name, saved and read: there, and equal.
#[test]
fn every_name_given_to_a_face_or_an_edge_of_a_lofts_copies_is_read_back_equal() {
    let (mut bodies, mut names, mut faults) = (0, 0, vec![]);
    for name in WAYS {
        let mut d = Document::new();
        let w = way(&mut d, name);
        let m = build(&d, w.body);
        let edges: Vec<(usize, PickName)> = (0..m.edge_info.len()).filter_map(|i| Some((i, m.edge_name(i)?))).collect();
        let faces: Vec<(usize, PickName)> = (0..m.face_info.len()).filter_map(|i| Some((i, m.face_name(i)?.clone()))).collect();
        assert!(edges.iter().any(|(_, n)| n.faces.iter().any(|f| f.item == w.loft && f.role == "side")), "{name}: a Loft side's edge is named");
        let f = d.fillet(w.body, 0.5, edges.iter().map(|(i, _)| m.edge_info[*i].middle).collect()).unwrap();
        d.set_pick_names(f, edges.iter().map(|(_, n)| Some(n.clone())).collect());
        let s = d.shell_faces(f, 0.5, faces.iter().map(|(i, _)| FacePick { point: m.face_info[*i].middle, normal: m.face_info[*i].normal.unwrap_or([0., 0., 1.]) }).collect()).unwrap();
        d.set_pick_names(s, faces.iter().map(|(_, n)| Some(n.clone())).collect());
        let text = d.to_json();
        let back = Document::from_json(&text).unwrap();
        for (item, given) in [(f, &edges), (s, &faces)] {
            let read = &back.item(item).unwrap().pick_names;
            for (k, (i, n)) in given.iter().enumerate() {
                if read.get(k).and_then(Option::as_ref) != Some(n) {
                    faults.push(format!("{name}: {} {i} named {n:?} reads back {:?}", if item == f { "edge" } else { "face" }, read.get(k)));
                }
            }
        }
        if back.to_json() != text { faults.push(format!("{name}: the file read back does not save byte for byte")); }
        if !back.open_notes().is_empty() { faults.push(format!("{name}: said on opening {:?}", back.open_notes())); }
        bodies += 1;
        names += edges.len() + faces.len();
    }
    eprintln!("names given to a Loft's copies read back: {bodies} bodies, {names} names, {} faults", faults.len());
    assert!(faults.is_empty(), "{} names not read back as given:\n{}", faults.len(), faults.join("\n"));
}

/// The ten kinds of `loftsides.rs` and `loft-start`'s stored end at a Loft's side.
const KINDS: [&str; 11] = ["a Fillet's pick", "a Chamfer's pick", "a Sketch on Face", "a Shell's open face", "a Hole on the face",
    "a Hole's edge distances", "a Linear Pattern's direction", "a Circular Pattern's axis", "a sketch's line on the face",
    "a sketch's line on a free plane", "a stored end at a Loft's side"];

/// The reference `kind` made on the copy of `w`; its row.
fn reference(d: &mut Document, w: &Way, kind: &str) -> ItemId {
    let (body, t, n) = (w.body, &w.at, &w.dir);
    let m = build(d, body);
    let unit = |v: [f64; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|c| c / l) };
    // The copy's top (the second section's cap); its side facing away from the rest of the
    // body: along Line 2 (+x as drawn: at z 10 it is at x 8.5, its outward normal along
    // (20, 0, 3)) or along Line 4 (-x: at x -6.5, along (-20, 0, 7)); that side's top edge; and
    // the top's edge along Line 1 (-y as drawn).
    let drill = FacePick { point: t([2., 1., 20.]), normal: n([0., 0., 1.]) };
    let top = m.face_at(drill.point, drill.normal).expect("the copy's top") as usize;
    let (on, normal, edge) = if w.out > 0. { ([8.5, 1., 10.], [20., 0., 3.], [7., 1., 20.]) } else { ([-6.5, 1., 10.], [-20., 0., 7.], [-3., 1., 20.]) };
    let side = m.face_at(t(on), n(unit(normal))).expect("the copy's outward side") as usize;
    let (fe, re) = (t([2., -3., 20.]), t(edge));
    let finish = |d: &mut Document, chamfer: bool| {
        let name = m.edge_name(m.edge_at(re).unwrap() as usize).expect("the copy's edge has a name");
        let f = if chamfer { d.chamfer(body, 1., vec![re]) } else { d.fillet(body, 1., vec![re]) }.unwrap();
        d.set_pick_names(f, vec![Some(name)]);
        f
    };
    match kind {
        "a Fillet's pick" => finish(d, false),
        "a Chamfer's pick" => finish(d, true),
        "a Sketch on Face" => {
            let (name, grid, plane) = m.sketch_support(side).expect("a named flat side carries a sketch");
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let s = d.add_sketch(plane);
            d.attach_sketch(s, body, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            d.try_sketch_add(s, rect([0.; 2], 4., 4.)).unwrap();
            d.extrude(s, 3.).unwrap()
        }
        "a Shell's open face" | "a Hole on the face" => {
            let at = FacePick { point: m.face_info[side].middle, normal: m.face_info[side].normal.unwrap() };
            let f = if kind == "a Shell's open face" { d.shell(body, 1., Some(at)) } else { d.hole(body, 2., Some(3.), at) }.unwrap();
            d.set_pick_names(f, vec![m.face_name(side).cloned()]);
            f
        }
        "a Hole's edge distances" => {
            let p = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), drill, m.face_name(top)).unwrap();
            let x = p.edge_at(m.edge_at(fe).unwrap() as usize, fe).unwrap();
            let y = p.edge_at(m.edge_at(re).unwrap() as usize, re).unwrap();
            let (_, names) = p.from_edges(&[x, y]).unwrap();
            let (at, names) = p.at_edge_distances(&names, [3., 2.]).unwrap();
            let h = d.hole(body, 2., None, at).unwrap();
            d.set_pick_names(h, names);
            h
        }
        "a Linear Pattern's direction" | "a Circular Pattern's axis" => {
            let h = d.hole(body, 1., None, drill).unwrap();
            let holed = build(d, h);
            let i = holed.edge_at(fe).unwrap() as usize;
            if kind == "a Linear Pattern's direction" { d.pattern_on_edge(h, 2., 3, holed.straight_edge_name(i).unwrap()).unwrap() } else {
                let p = d.pattern_about_pick(h, 90., 2, holed.edge_name(i).unwrap()).unwrap();
                assert!(d.set_whole_body(p, true));
                p
            }
        }
        "a sketch's line on the face" | "a sketch's line on a free plane" => {
            let (s, es) = if kind == "a sketch's line on the face" {
                let (name, grid, plane) = m.sketch_support(top).unwrap();
                let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
                let s = d.add_sketch(plane);
                let es = m.project_edges(&name, fr).unwrap();
                d.attach_sketch(s, body, name, grid, plane, (fr.position, fr.rotation)).unwrap();
                (s, es.to_vec())
            } else {
                let s = d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap();
                let q = MeshEngine::new().build(&d.sketch_projection_query(s, &[body], &Default::default(), &Default::default()).unwrap()).unwrap();
                (s, q.sketch_edges.to_vec())
            };
            d.try_sketch_add(s, rect([0.; 2], 10., 3.)).unwrap();
            // The copy's edge between its side along Line 2 and its top, found by the faces it lies on.
            let (on_side, on_top) = (m.face_name(side).unwrap().faces[0].clone(), m.face_name(top).unwrap().faces[0].clone());
            let e = es.into_iter().find(|e| e.unique && e.name.faces.contains(&on_side) && e.name.faces.contains(&on_top)
                && matches!(e.curve, Some(ProjectedCurve::Line { .. })))
                .expect("the copy's side's top edge to convert");
            let c = d.edit_on_part(s, None, |d| d.convert_edges(s, &[e], true)).unwrap()[0];
            d.edit_on_part(s, None, |d| d.sketch_constrain_many(s, &[Constraint::Equal(1, c), Constraint::Length(2, 3.)])).unwrap();
            d.extrude(s, 3.).unwrap()
        }
        "a stored end at a Loft's side" => {
            // As review AL's `loft-start`: a block cut by the body, one of its top edges running
            // through the copy, so that it is left in two pieces, each ending at a side of the
            // copy; a Chamfer on one piece, its name's stored end on the copy's side along
            // Line 3. The block is x 3 to 18 (by `out`, on the side of the copy facing away from
            // the rest of the body), y -20 to 20, z 1 to 15 as drawn, placed where the copy is;
            // its edge at x 3, z 15 crosses the copy between y -4 and 5.5.
            let corners = [[3. * w.out, -20., 1.], [18. * w.out, 20., 15.]].map(|p| t(p));
            let lo: [f64; 3] = std::array::from_fn(|i| corners[0][i].min(corners[1][i]));
            let hi: [f64; 3] = std::array::from_fn(|i| corners[0][i].max(corners[1][i]));
            let s = sketch(d, lo[2], rect([(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2.], hi[0] - lo[0], hi[1] - lo[1]));
            let block = d.extrude(s, hi[2] - lo[2]).unwrap();
            let cut = d.combine_at(CombineMode::Cut, &[block, body]).unwrap();
            let at = t([3. * w.out, 12., 15.]);
            let part = build(d, cut);
            let name = part.edge_name(part.edge_at(at).unwrap() as usize).expect("the block's edge has a name");
            assert!(name.ends.iter().flatten().any(|f| f.item == w.loft && f.role == "side"), "{kind}: the edge ends at the copy's side: {name:?}");
            let c = d.chamfer(cut, 1., vec![at]).unwrap();
            d.set_pick_names(c, vec![Some(name)]);
            c
        }
        _ => unreachable!(),
    }
}

/// N-341 (3): each kind of reference by each way a Loft's face arrives in a body: made on the
/// copy, the Loft (directly) or the copying feature moved 3 along y, saved, reopened. Reopened,
/// each stands where it stood (its volume and the middles of its faces), the reopened file saves
/// byte for byte as the first, and nothing is said on opening.
#[test]
fn every_reference_to_a_lofts_copy_reopens_where_it_was_saved() {
    let mut faults = vec![];
    let mut cells = 0;
    for name in WAYS {
        for kind in KINDS {
            let mut d = Document::new();
            let w = way(&mut d, name);
            let root = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reference(&mut d, &w, kind)))
                .unwrap_or_else(|_| panic!("{kind} on {name} could not be made"));
            d.set_position(w.move_it, [0., 3., 0.]);
            let saved = state(&d, root);
            let text = d.to_json();
            let reopened = Document::from_json(&text).unwrap();
            let again = state(&reopened, root);
            let mut wrong = vec![];
            if again != saved { wrong.push(format!("reopened {again:?}, saved {saved:?}")); }
            if reopened.to_json() != text { wrong.push("the reopened file does not save byte for byte as the first".into()); }
            if !reopened.open_notes().is_empty() { wrong.push(format!("said on opening: {:?}", reopened.open_notes())); }
            if saved.0.is_none() || !saved.2.is_empty() { wrong.push(format!("not built as saved: {saved:?}")); }
            if !wrong.is_empty() { faults.push(format!("{kind} on {name}: {}", wrong.join("; "))); }
            cells += 1;
        }
    }
    eprintln!("references to a Loft's copies reopened: {} ways by {} kinds, {cells} cells, {} faults", WAYS.len(), KINDS.len(), faults.len());
    assert!(faults.is_empty(), "{} of {cells} reopen elsewhere or say otherwise:\n{}", faults.len(), faults.join("\n"));
}

// Review BE's regression (second read, `corners.rs` at its end), as written; its helpers as
// in `corners.rs`, its files in a place of its own rather than in the reviewer's folder.
fn section(d: &mut Document, plane: Plane, at: [f64; 3], o: Outline) -> ItemId {
    let id = d.add_sketch_placed(plane, at, [0.; 3]).unwrap();
    d.try_sketch_add(id, o).unwrap();
    id
}
fn loft(d: &mut Document, outlines: &[Outline]) -> ItemId {
    let ids: Vec<ItemId> = outlines.iter().enumerate().map(|(i, o)| section(d, Plane::Xy, [0., 0., 20. * i as f64], o.clone())).collect();
    d.loft(&ids).unwrap()
}
fn square(w: f64) -> Outline { rect([0.; 2], w, w) }

#[test]
fn copy_of_loft_keeps_the_finished_corner_on_reopen() {
    let place = temp_place::TempPlace::new("loftcopies");
    let evidence = |n: &str| place.join(format!("{n}.solid"));
    let dump = |n: &str, d: &Document| std::fs::write(evidence(n), d.to_json()).unwrap();
    let mut bad=Vec::new();
    for spacing in [20.,10.,0.] {
        for bevel in [false,true] {
            let mut d=Document::new();
            let l=loft(&mut d,&[square(10.),square(10.)]);
            let (r,x)=if spacing==0. {
                (d.mirror(l,solid_engine::Plane3::Yz,10.,true).unwrap(),25.)
            }else{
                (d.pattern(l,PatternKind::Linear{axis:Axis::X,spacing,count:2}).unwrap(),5.+spacing)
            };
            let m=build(&d,r);
            let at=[x,5.,10.];
            let p=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
            let f=if bevel{d.chamfer(r,1.,vec![at])}else{d.fillet(r,1.,vec![at])}.unwrap();
            d.set_pick_names(f,vec![Some(p)]);
            d.set_position(r,[0.,10.,0.]);
            let live=build(&d,f);
            assert!(live.exact && live.centre[1]<10.);
            let a=format!("roundtrip{spacing}_{bevel}");
            dump(&a,&d);
            let disk=Document::open(&evidence(&a)).unwrap();
            let after=build(&disk,f);
            if !after.exact || after.centre[1]>=10. || disk.to_json()!=d.to_json() || !disk.open_notes().is_empty(){
                bad.push((a,live.centre[1],after.centre[1]));
            }
        }
    }
    assert!(bad.is_empty(), "lost a finish on reopen {bad:?}");
}

fn proof(name:&str,d:&Document)->Document {
    let at=std::path::PathBuf::from(std::env::var_os("E").unwrap());
    let folder=temp_place::TempPlace::inside(&at,"check");
    let p=folder.join("part.solid");
    std::fs::write(&p,d.to_json()).unwrap();
    std::fs::copy(&p,at.join(format!("{name}.solid"))).unwrap();
    let back=Document::open(&p).unwrap();
    assert!(back.open_notes().is_empty(),"{name} {:?}",back.open_notes());
    assert!(back.to_json()==d.to_json(),"{name} bytes differ");
    back
}

#[test]
fn third_read_ends(){
 for (i,x) in [(2,15.),(5,19.)] {
  let mut d=Document::new();
  let w=way(&mut d,WAYS[i]);
  let f=reference(&mut d,&w,KINDS[10]);
  let cut=f-1;
  let n=d.item(f).unwrap().pick_names[0].clone().unwrap();
  println!("ORIGINAL way={i} edge={n:?}");
  for (phase,dx,dy,spacing) in [
     ("initial",0.,0.,0.),("table",0.,3.,0.),
     ("both",if i==2 {7.5} else {11.5},3.,0.),
     ("first",if i==2 {10.} else {13.25},3.,0.),
     ("bothKept",9.,3.,if i==2 {3.} else {3.5}),
     ("clear",0.,29.,0.)] {
    let mut doc=Document::from_json(&d.to_json()).unwrap();
    if spacing!=0. {
        if i==2 {assert!(doc.set_pattern(w.body,PatternKind::Linear{axis:Axis::X,spacing,count:2}));}
        else {assert!(doc.set_mirror(w.body,solid_engine::Plane3::Yz,spacing,true));}
    }
    doc.set_position(w.body,[dx,dy,0.]);
    let back=proof(&format!("end{i}-{phase}"),&doc);
    let saved=state(&doc,f);
    assert_eq!(saved,state(&back,f));
    let m=build(&back,cut);
    let took=saved.0.map(|v|m.volume-v);
    let now=m.named_edge_index(&n).map(|idx|(&m.edge_info[idx].middle,m.edge_info[idx].length));
    let pieces:Vec<_>=m.edge_info.iter().enumerate().filter(|(_,e)|(e.middle[0]-x).abs()<1e-5 && (e.middle[2]-15.).abs()<1e-5).map(|(k,e)|(e.middle[1],e.length,m.edge_name(k).map(|p|p.ends.iter().flatten().filter(|f|f.item==3).map(|f|(f.curve,f.copies())).collect::<Vec<_>>()))).collect();
    println!("END {i} {phase} exact={} at={now:?} removed={took:?} unheld={} why={:?} pieces={pieces:?}",m.exact,saved.3,saved.2);
  }
 }
}

#[test]
fn third_read_more_routes(){
 for route in ["grid","patternOfPattern","mirrorPattern","patternOfPart","joinedLinear","joinedMirror","joinedCircular","mirrorOnly","filletedPattern","sideHolePattern"] {
    let mut d=Document::new();
    let w=way(&mut d,"directly");let l=w.loft;
    let lin=|d:&mut Document,b,axis,spacing|d.pattern(b,PatternKind::Linear{axis,spacing,count:2}).unwrap();
    let body=match route {
      "grid"=>d.pattern(l,PatternKind::LinearGrid{axis:Some(Axis::X),spacing:30.,count:2,second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2}}).unwrap(),
      "patternOfPattern"=>{let p=lin(&mut d,l,Axis::X,30.);lin(&mut d,p,Axis::Y,24.)},
      "mirrorPattern"=>{let p=lin(&mut d,l,Axis::X,30.);d.mirror(p,solid_engine::Plane3::Yz,50.,true).unwrap()},
      "patternOfPart"=>{let s=sketch(&mut d,-5.,rect([0.;2],24.,18.));let block=d.extrude(s,5.).unwrap();let joined=d.combine_at(CombineMode::Union,&[block,l]).unwrap();let p=lin(&mut d,joined,Axis::X,30.);d.set_whole_body(p,true);p},
      "joinedLinear"=>lin(&mut d,l,Axis::X,12.),
      "joinedMirror"=>d.mirror(l,solid_engine::Plane3::Yz,8.,true).unwrap(),
      "joinedCircular"=>d.pattern(l,PatternKind::Circular{axis:Axis::Z,center:[9.,0.,0.],angle:90.,count:2}).unwrap(),
      "mirrorOnly"=>d.mirror(l,solid_engine::Plane3::Yz,15.,false).unwrap(),
      _=>{let prev=reference(&mut d,&w,if route=="filletedPattern"{KINDS[0]}else{KINDS[4]});let p=lin(&mut d,prev,Axis::X,30.);d.set_whole_body(p,true);p},
    };
    let Ok(m)=MeshEngine::new().build(&d.tagged_solid_of(body).unwrap()) else {println!("FAILEDSTOCK {route}");continue;};
    let mut across=vec![];let mut count=0;let mut depth=0;
    for (k,e) in m.edge_info.iter().enumerate(){
        let Some(p)=m.edge_name(k) else{continue};
        count+=1;
        if p.faces.iter().all(|f|f.item==l && f.role=="side") && p.faces.len()==2 {
          let slots:Vec<_>=p.faces.iter().map(|f|f.parents.iter().filter(|g|g.role.starts_with("instance ")).map(|g|(&g.role,g.item)).collect::<Vec<_>>()).collect();
          depth=depth.max(slots[0].len());
          if slots[0]!=slots[1] && !slots[0].is_empty() && !slots[1].is_empty(){
            println!("CROSS {route} {:?} {:?} {:?}",e.middle,slots,p.faces.iter().map(|f|f.curve).collect::<Vec<_>>());
            across.push(k);
          }
        }
    }
    let faces:Vec<_>=(0..m.face_info.len()).filter_map(|i|Some((i,m.face_name(i)?.clone()))).collect();
    println!("ROUTE {route} exact={} vol={:.6} namedEdges={count} faces={} maxdepth={depth} cross={}",m.exact,m.volume,faces.len(),across.len());
    if !m.exact || count==0 {continue}
    let mut all=Document::from_json(&d.to_json()).unwrap();
    let edges:Vec<_>=(0..m.edge_info.len()).filter_map(|k|Some((k,m.edge_name(k)?))).collect();
    let f=all.fillet(body,0.5,edges.iter().map(|(k,_)|m.edge_info[*k].middle).collect()).unwrap();
    all.set_pick_names(f,edges.iter().map(|(_,p)|Some(p.clone())).collect());
    let shell=all.shell_faces(f,0.5,faces.iter().map(|(k,_)|FacePick{point:m.face_info[*k].middle,normal:m.face_info[*k].normal.unwrap_or([0.,0.,1.])}).collect()).unwrap();
    all.set_pick_names(shell,faces.iter().map(|(_,p)|Some(p.clone())).collect());
    let read=proof(&format!("names-{route}"),&all);
    for id in [f,shell] {assert_eq!(read.item(id).unwrap().pick_names,all.item(id).unwrap().pick_names);}
    let target=match route{
       "grid"|"patternOfPattern"=>[37.,25.,20.],
       "mirrorPattern"=>[63.,1.,20.],
       "patternOfPart"|"sideHolePattern"=>[37.,1.,20.],
       "filletedPattern"=>[27.,1.,20.],
       "mirrorOnly"=>[33.,1.,20.],
       _=>if let Some(idx)=across.first(){m.edge_info[*idx].middle}else{continue}
    };
    let Some(idx)=m.edge_at(target) else{println!("NOEDGE {route}");continue};
    let Some(name)=m.edge_name(idx as usize) else {println!("UNNAMED {route}");continue};
    let f=d.chamfer(body,0.3,vec![target]).unwrap();
    d.set_pick_names(f,vec![Some(name.clone())]);
    d.set_position(body,[0.,3.,0.]);
    let back=proof(&format!("finish-{route}"),&d);
    let saved=state(&d,f);
    assert_eq!(saved,state(&back,f));
    let stock=build(&back,body);
    let expected=[target[0],target[1]+3.,target[2]];
    let resolved=stock.named_edge_index(&name).map(|k| {
      let local=stock.edge_info[k].middle;
      let off=back.item(body).unwrap().position;
      [local[0]+off[0],local[1]+off[1],local[2]+off[2]]
    });
    let h=back.build_history(f,&mut MeshEngine::new(),&||false).unwrap();
    if let Some(m)=h.rows[&f].mesh.as_ref(){
       let near=m.face_info.iter().filter(|info|(0..3).all(|k|(info.middle[k]-expected[k]).abs()<5.)).map(|f|f.middle).collect::<Vec<_>>();
       println!("FINISHED {route} exact={} near={near:?} words={}",m.exact,back.pick_description(&name));
    }
    println!("PLACEMENT {route} expect={expected:?} got={resolved:?} volume={:?} issues={:?} name={}",saved.0,saved.2,name.description);
    if let Ok(at)=resolved{assert!((0..3).all(|k|(at[k]-expected[k]).abs()<1e-4),"{route}");}
 }
}

#[test]
fn third_read_distinct(){
 for (i,x) in [(2,15.),(5,19.)]{
    let mut d=Document::new();
    let w=way(&mut d,WAYS[i]);
    let f=reference(&mut d,&w,KINDS[10]);
    let cut=f-1;
    let name=d.item(f).unwrap().pick_names[0].clone().unwrap();
    for dy in [-11.,11.,-16.,16.] {
        let mut doc=Document::from_json(&d.to_json()).unwrap();
        if i==2{
            assert!(doc.set_pattern(w.body,PatternKind::Linear{axis:Axis::Y,spacing:-dy,count:2}));
        }else{
            assert!(doc.set_mirror(w.body,solid_engine::Plane3::Xz,-dy/2.,true));
        }
        doc.set_position(w.body,[x-3.,dy,0.]);
        let read=proof(&format!("distinct{i}-{dy}"),&doc);
        let m=build(&read,cut);
        let saved=state(&doc,f);
        assert_eq!(saved,state(&read,f));
        let edges:Vec<_>=m.edge_info.iter().enumerate().filter(|(_,e)|(e.middle[0]-x).abs()<1e-5 && (e.middle[2]-15.).abs()<1e-5)
         .map(|(k,e)|(e.middle[1]-e.length/2.,e.middle[1]+e.length/2.,m.edge_name(k).map(|p|p.ends.iter().flatten().filter(|f|f.item==3).map(|f|(f.curve,f.copies())).collect::<Vec<_>>()))).collect();
        let resolves=m.named_edge_index(&name).ok().map(|idx|(&m.edge_info[idx].middle,m.edge_info[idx].length));
        println!("DISTINCT {i} {dy} exact={} at={resolves:?} unheld={} issues={:?} pieces={edges:?}",m.exact,saved.3,saved.2);
    }
 }
}

#[test]
fn third_read_grid_copy_number(){
    let mut d=Document::new();
    let l=loft(&mut d,&[square(10.),square(10.)]);
    let p=d.pattern(l,PatternKind::LinearGrid{axis:Some(Axis::X),spacing:30.,count:2,
        second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2}}).unwrap();
    let m=build(&d,p);
    assert!(m.exact && (m.volume-8000.).abs()<1e-6);
    let mut bad=vec![];
    for x in [0.,30.] { for y in [0.,24.] {
        let side=m.face_at([x+5.,y,10.],[1.,0.,0.]).unwrap() as usize;
        let edge=m.edge_at([x+5.,y,20.]).unwrap() as usize;
        let vertical=m.edge_at([x+5.,y+5.,10.]).unwrap() as usize;
        for pick in [m.face_name(side).unwrap().clone(),m.edge_name(edge).unwrap(),m.edge_name(vertical).unwrap()] {
            let words=d.pick_description(&pick);
            println!("GRID {x} {y} {words}");
            if words.contains("copy 201 ") || words.contains("copy 202 "){bad.push(words);}
        }
    }}
    assert!(bad.is_empty(),"a two-by-two pattern only contains four copies, got {bad:?}");
}

#[test]
fn fourth_nested() {
    for kind in ["gridMirror","gridLinear","gridGrid","circular","oneX","oneY"] {
        let mut d=Document::new();
        let l=loft(&mut d,&[square(10.),square(10.)]);
        let linear=|axis|PatternKind::Linear{axis,spacing:20.,count:2};
        let grid=|dx,dy| PatternKind::LinearGrid{axis:Some(Axis::X),spacing:dx,count:2,second:solid_model::PatternDirection{axis:Axis::Y,spacing:dy,count:2}};
        let (p,x,y) = match kind {
            "gridMirror"=>{
                let a=d.mirror(l,solid_engine::Plane3::Yz,10.,true).unwrap();
                (d.pattern(a,grid(48.,24.)).unwrap(),68.,24.)
            }
            "gridLinear"=>{
                let a=d.pattern(l,linear(Axis::X)).unwrap();
                (d.pattern(a,grid(48.,24.)).unwrap(),68.,24.)
            }
            "gridGrid"=>{
                let a=d.pattern(l,grid(20.,20.)).unwrap();
                (d.pattern(a,grid(48.,48.)).unwrap(),68.,68.)
            }
            "circular"=>(d.pattern(l,PatternKind::Circular{axis:Axis::Z,center:[10.,0.,0.],angle:180.,count:2}).unwrap(),20.,0.),
            "oneX"=>(d.pattern(l,linear(Axis::X)).unwrap(),20.,0.),
            _=>(d.pattern(l,linear(Axis::Y)).unwrap(),0.,20.),
        };
        let back=proof(kind,&d);
        let m=build(&back,p);
        let edge=m.edge_at([x+5.,y,20.]).unwrap();
        let n=m.edge_name(edge as usize).unwrap();
        println!("NEST {kind} {:?} {:?} {} {}",m.min,m.max,m.exact,d.pick_description(&n));
    }
}

#[test]
fn fourth_hole(){
    let root=std::path::PathBuf::from(std::env::var_os("E").unwrap());
    for path in std::iter::once(root.join("old.solid")).chain(std::fs::read_dir(&root).unwrap().map(|d|d.unwrap().path()).filter(|p|p.file_name().unwrap().to_string_lossy().starts_with("hole")).map(|p|p.join("part.solid")).filter(|p|p.exists())){
        let d=Document::open(&path).unwrap();
        let h=d.build_history(5,&mut MeshEngine::new(),&||false).unwrap();
        let row=&h.rows[&5];
        let label=path.strip_prefix(&root).unwrap().display();
        if let Some(reason)=row.reason(){println!("HOLE {label} failed {reason}");continue}
        let m=row.mesh.as_ref().unwrap();
        let pts:Vec<_>=m.face_triangles().filter(|t|m.face_info[t.0 as usize].normal.is_none()).flat_map(|t|t.1).collect();
        let lo:[f64;3]=std::array::from_fn(|k|pts.iter().map(|p|p[k]).fold(f64::INFINITY,f64::min));
        let hi:[f64;3]=std::array::from_fn(|k|pts.iter().map(|p|p[k]).fold(f64::NEG_INFINITY,f64::max));
        println!("HOLE {label} exact={} volume={:.9} centre={:?} bore={lo:?}..{hi:?} resolved={:?}",m.exact,m.volume,m.centre,m.resolved_hole_entries().collect::<Vec<_>>());
    }
}

#[test]
fn a_removed_grid_row_is_not_copy_202() {
    let mut wrong=Vec::new();
    for row in 1..=2 {
        for col in 1..=2 {
            let mut d=Document::new();
            let l=loft(&mut d,&[square(10.),square(10.)]);
            let p=d.pattern(l,PatternKind::LinearGrid{
                axis:Some(Axis::X),spacing:30.,count:2,
                second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2},
            }).unwrap();
            let at=[30.*(col-1) as f64 + 5.,24.*(row-1) as f64,20.];
            let m=build(&d,p);
            let name=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
            let f=d.chamfer(p,1.,vec![at]).unwrap();
            d.set_pick_names(f,vec![Some(name)]);
            assert!(state(&d,f).2.is_empty());
            assert!(d.set_pattern(p,PatternKind::Linear{axis:Axis::X,spacing:30.,count:2}));
            let before=state(&d,f);
            let back=Document::from_json(&d.to_json()).unwrap();
            assert_eq!(before,state(&back,f));
            let words=back.pick_description(back.item(f).unwrap().pick_names[0].as_ref().unwrap());
            println!("TOGGLE row {row} column {col} -> {words}, issues {:?}",before.2);
            if row==1 {assert!(before.2.is_empty());}
            else {
                assert!(before.2.iter().any(|s|s.contains("is gone")));
                if before.2.iter().any(|s|s.contains("copy 201 ") || s.contains("copy 202 ")) {wrong.push((row,col));}
            }
        }
    }
    assert!(wrong.is_empty(),"bad ordinals after turning off Second direction {wrong:?}");
}
