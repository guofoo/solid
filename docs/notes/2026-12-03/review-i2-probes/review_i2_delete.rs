
#[path="support/temp_place.rs"] mod temp_place;
use solid_model::Document;
use std::collections::HashSet;
fn health(doc:&Document,code:&str){
    let mut e=solid_engine::MeshEngine::new();
    for root in doc.roots(){
        if root.is_body(){let h=doc.build_history(root.id,&mut e,&||false).unwrap();println!("HEALTH {code} {} volume={:?} own_fail={:?} waits={:?}",root.name,h.rows.get(&root.id).and_then(|r|r.mesh.as_ref()).map(|m|(m.volume,m.exact)),h.failed_items(doc).map(|i|i.name.as_str()).collect::<Vec<_>>(),h.rows.iter().filter_map(|(id,r)|r.waiting_for.map(|w|(*id,w))).collect::<Vec<_>>());}
        else if matches!(root.kind,solid_model::Kind::Sketch(_)){println!("HEALTH {code} {} support_query={} stock={:?}",root.name,doc.sketch_plane_query(root.id).is_some(),doc.sketch_stock(root.id));}
    }
}
fn cycle(doc:&mut Document,ids:&[u64],code:&str,post:impl FnOnce(&Document)){
    let tmp=temp_place::TempPlace::new("review-i2");
    let path=tmp.join("part.solid");doc.save(&path).unwrap();
    let before=std::fs::read(&path).unwrap();
    let plan=doc.delete_plan(ids,&HashSet::new()).unwrap();
    println!("{code}: asks={} {} | {} | alone={:?} rows={:?}",plan.asks(),plan.question(),plan.confirm_label(),plan.alone_label(),plan.rows);
    let got=if plan.asks(){doc.delete_planned(&plan).map(|(_,m)|m)}else{doc.delete_rows(ids,&HashSet::new()).map(|(_,m,_)|m)};
    println!("{code}: result={got:?}; survivors={:?}",doc.items().iter().map(|i|(i.id,i.name.as_str())).collect::<Vec<_>>());
    if got.is_ok(){doc.save(&path).unwrap();let opened=Document::open(&path).unwrap();assert_eq!(opened.to_json(),doc.to_json());println!("{code}: reopened count={} and serialization identical",opened.items().len());
        health(&opened,code);post(&opened);assert!(doc.undo());doc.save(&path).unwrap();assert_eq!(before,std::fs::read(&path).unwrap());println!("{code}: undo bytes=true");}
}
mod projections {
use super::cycle;
use solid_engine::{Constraint, Engine, Mesh, MeshEngine, Plane, Plane3, ProjectedCurve, ProjectedEdge, P2};
use solid_model::{CombineMode, Document, DrawRelation, ItemId, Shape, ShapeKind, SketchDatum};
use std::collections::HashSet;
use std::sync::Arc;


fn projected(doc: &Document, sketch: ItemId, engine: &mut MeshEngine) -> Arc<Mesh> {
    engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap()
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}
fn reaches(edge: &ProjectedEdge, point: P2) -> bool {
    edge.curve.is_some_and(|curve| {
        let at = curve.nearest(point);
        close(at[0], point[0]) && close(at[1], point[1])
    })
}
fn at(mesh: &Mesh, point: u32) -> P2 {
    assert!(mesh.sketch_error.is_none(), "{:?}", mesh.sketch_error);
    mesh.sketch_geometry.as_ref().unwrap().points.iter().find(|r| r.0 == point).unwrap().1
}
fn line(mesh: &Mesh, axis: usize, coordinate: f64, allow: impl Fn(&ProjectedEdge) -> bool) -> ProjectedEdge {
    mesh.sketch_edges.iter().find(|e| {
        allow(e) && matches!(e.curve, Some(ProjectedCurve::Line { a, b })
            if close(a[axis], coordinate) && close(b[axis], coordinate))
    }).unwrap_or_else(|| panic!("no projected line on axis {axis} at {coordinate}: {:?}", mesh.sketch_edges)).clone()
}
fn dimension_to(doc: &mut Document, sketch: ItemId, point: u32, edge: &ProjectedEdge, gap: f64) {
    doc.edit_on_part(sketch, None, |d| {
        let curve = d.convert_edges(sketch, std::slice::from_ref(edge), true)?[0];
        d.sketch_constrain(sketch, Constraint::DistanceToLine(point, curve, gap))
    }).unwrap();
}
fn box_at(doc: &mut Document, width: f64, x: f64) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width, height: 10., depth: 10. });
    doc.set_position(id, [x, 0., 0.]);
    id
}
#[test]
fn base_and_ref(){
for refplane in [false,true]{
    let mut doc = Document::new();
    let a = box_at(&mut doc, 20., -20.);
    let b = box_at(&mut doc, 20., 20.);
    let s = if refplane{ let rp=doc.add_reference_plane(solid_model::ReferencePlane{support:solid_model::PlaneSupport::Base(Plane::Xy),offset:0.},vec![]).unwrap();doc.add_sketch_on_plane(rp).unwrap()}else{doc.add_sketch(Plane::Xy)};
    let p = doc.sketch_add_point(s, [-8., 7.], &[]).unwrap();
    let q = doc.sketch_add_point(s, [8., 7.], &[]).unwrap();
    let mut engine = MeshEngine::new();
    let edges = projected(&doc, s, &mut engine);
    let right = line(&edges, 0, -10., |e| e.source == Some(a) && e.unique && e.name.faces.len() == 1);
    let left = line(&edges, 0, 10., |e| e.source == Some(b) && e.unique && e.name.faces.len() == 2);
    let lost = right.name.description.clone();
    dimension_to(&mut doc, s, p, &right, 2.);
    dimension_to(&mut doc, s, q, &left, 2.);
cycle(&mut doc,&[a],if refplane{"REF"}else{"BASE"},|_|{}); }
}
#[test]
fn copied_edge(){
    let mut doc = Document::new();
    let stock = box_at(&mut doc, 20., -20.);
    let mirror = doc.mirror(stock, Plane3::Yz, 0., true).unwrap();
    let s = doc.add_sketch(Plane::Xy);
    let p = doc.sketch_add_point(s, [8., 7.], &[]).unwrap();
    let mut engine = MeshEngine::new();
    let edges = projected(&doc, s, &mut engine);
    let left = line(&edges, 0, 10., |e| e.source == Some(mirror) && e.unique && e.name.faces.len() == 2);
    assert!(left.name.faces.iter().any(|face| !face.copies().is_empty()));
    dimension_to(&mut doc, s, p, &left, 2.);
cycle(&mut doc,&[mirror],"COPY",|d|{if d.item(s).is_some(){println!("COPY still there: {:?}", projected(d,s,&mut engine).sketch_error);}});
}
}
mod round_dimension {
use super::cycle;
use solid_engine::{
    Constraint, Engine, FacePick, Mesh, MeshEngine, Plane3, ProjectedCurve, ProjectedEdge,
    RoundDistanceFrom, RoundMeasure, P2,
};
use solid_model::{Document, ItemId, Shape, ShapeKind};
use std::sync::Arc;

fn query(doc: &Document, sketch: ItemId, engine: &mut MeshEngine) -> Arc<Mesh> {
    engine.build(&doc.sketch_plane_query(sketch).unwrap()).unwrap()
}
fn attach(doc: &mut Document, body: ItemId, mesh: &Mesh, pick: FacePick) -> ItemId {
    let face = mesh.face_at(pick.point, pick.normal).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let id = doc.add_sketch(plane);
    doc.attach_sketch(id, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    id
}
fn dimension(
    doc: &mut Document, sketch: ItemId, from: RoundDistanceFrom, edge: &ProjectedEdge,
) -> u32 {
    doc.edit_on_part(sketch, None, |doc| {
        let rim = doc.convert_edges(sketch, std::slice::from_ref(edge), true)?[0];
        let c = doc.sketch_geometry(sketch).unwrap().dimension_to_round(from, rim, RoundMeasure::Centre)
            .expect("analytic centre distance");
        doc.sketch_constrain_dimension(sketch, c, None)
    }).unwrap()
}
fn xy(mesh: &Mesh, point: u32) -> P2 {
    assert!(mesh.sketch_error.is_none(), "{:?}", mesh.sketch_error);
    mesh.sketch_geometry.as_ref().unwrap().points.iter().find(|row| row.0 == point).unwrap().1
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}
fn two_holes() -> (Document, ItemId, ItemId) {
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Box);
    d.set_shape(stock, Shape::Box { width: 80., height: 10., depth: 60. });
    let first = d.hole(stock, 10., None, FacePick { point: [6., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    let second = d.hole(first, 12., None, FacePick { point: [22., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    (d, first, second)
}
#[test]
fn round(){
    let (mut doc, first, second) = two_holes();
    let mut engine = MeshEngine::new();
    let body = engine.build(&doc.tagged_solid_of(second).unwrap()).unwrap();
    let sketch = attach(&mut doc, second, &body, FacePick { point: [0., 5., 12.], normal: [0., 1., 0.] });
    let p = doc.sketch_add_point(sketch, [13., 0.], &[]).unwrap();
    let mesh = query(&doc, sketch, &mut engine);
    let far = mesh.sketch_edges.iter().find(|e| !e.boundary && matches!(e.curve,
        Some(ProjectedCurve::Circle { center, radius }) if (center[0] - 6.).abs() < 1e-6 && (radius - 5.).abs() < 1e-6
    )).unwrap();
    let label = dimension(&mut doc, sketch, RoundDistanceFrom::Point(p), far);
    let name = doc.sketch_constraint_name(sketch, label).unwrap();
    assert!(name.contains("the rim of Hole 1"), "{name}");
    doc.sketch_set_round_measure(sketch, label, RoundMeasure::Farthest, |v| v).unwrap();
    near(xy(&query(&doc, sketch, &mut engine), p)[0], 13.);
 cycle(&mut doc,&[first],"RIM",|_|{});
}
}
mod divided {
use super::cycle;
use super::Document;use solid_engine::{Engine,MeshEngine};

#[test]
fn joined(){
    let source = include_str!("../../../docs/notes/2026-12-03/by-hand-7/fins-v1.solid");
    let mut doc = Document::from_json(source).unwrap();
    let mut engine = MeshEngine::new();
    assert!(doc.set_extrude(2, 8., false));
    let cut = engine.build(&doc.tagged_solid_of(8).unwrap()).unwrap();
    let at = [28.,8.,18.];
    let face = cut.face_at(at, [0.,1.,0.]).unwrap() as usize;
    let (name, grid, plane) = cut.sketch_support(face).unwrap();
    assert!(!name.ends.is_empty());
    let frame = cut.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, 8, name.clone(), grid, plane, (frame.position,frame.rotation)).unwrap();
cycle(&mut doc,&[8],"DIVIDED",|d|{if d.item(sk).is_some(){let m=engine.build(&d.sketch_plane_query(sk).unwrap()).unwrap();println!("DIVIDED frame={:?} error={:?}",m.sketch_frame,m.sketch_error);}});
}
}
mod fixed {
use super::cycle;
use solid_model::{Document,ShapeKind,Shape,FixedFace,CombineMode};use solid_engine::{Plane,Outline,MeshEngine,Engine};
fn scene() -> (Document, u64, u64) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [60., 40.] }).unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    let other = d.add(ShapeKind::Box);
    d.set_shape(other, Shape::Box { width: 20., height: 20., depth: 20. });
    d.set_position(other, [100., 10., 0.]);
    (d, plate, other)
}
fn attach(d: &mut Document, e: &mut MeshEngine, sketch: u64, body: u64, at: [f64; 3]) -> Result<String, String> {
    let m = e.build(&d.tagged_solid_of(body).unwrap()).unwrap();
    let face = m.face_at(at, [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(face).unwrap();
    let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    d.attach_sketch(sketch, body, name, grid, plane, (frame.position, frame.rotation))
}
fn sketch_on_plate(d: &mut Document, e: &mut MeshEngine, plate: u64, fixed: bool) -> u64 {
    if fixed {
        return d.add_face_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3], Some((FixedFace::Triangles, plate))).unwrap();
    }
    let s = d.add_sketch(Plane::Xz);
    attach(d, e, s, plate, [0., 10., 0.]).unwrap();
    s
}
#[test]
fn fixed(){
for mode in 0..3{
let (mut d,plate,_)=scene();let mut e=MeshEngine::new();let sk=sketch_on_plate(&mut d,&mut e,plate,true);
d.sketch_add(sk,Outline::Circle{center:[8.,0.],radius:3.}).unwrap();
if mode==0 {let ins=d.extrusion_inputs(CombineMode::Union,&[sk],None);println!("fixed join before deletion={ins:?}");assert_eq!(ins,Ok(Some((sk,plate))));}
if mode==1{d.extrude_on_body(CombineMode::Union,plate,sk,3.).unwrap();} else if mode==2 {d.set_separate_body(sk,true);d.extrude(sk,3.).unwrap();}
cycle(&mut d,&[plate],&format!("FIXED-{mode}"),|d|{if d.item(sk).is_some(){println!("orphan stock={:?} sketch plane={:?} union={:?} cut={:?}",d.sketch_stock(sk),d.sketch_plane_query(sk),d.extrusion_inputs(CombineMode::Union,&[sk],None),d.extrusion_inputs(CombineMode::Cut,&[sk],None));}});
}
}
}
mod cylinder {
use super::cycle;
// Hole on a cylinder, using the exact placement and volume paths.
use solid_engine::{CylinderHolePick, Mesh, MeshEngine, MeshHit, MeshPart, P3};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
use solid_engine::Engine;
fn build(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let mesh = engine
        .build_within(&doc.tagged_solid_of(id).unwrap(), CPU)
        .unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh
}
fn cylinder(doc: &mut Document, radius: f64, height: f64) -> ItemId {
    let id = doc.add(ShapeKind::Cylinder);
    doc.set_shape(id, Shape::Cylinder { radius, height });
    doc.set_position(id, [0.; 3]);
    id
}
fn pick(mesh: &Mesh, point: P3, outward: P3) -> CylinderHolePick {
    let face = mesh
        .face_at(point, outward)
        .expect("the displayed cylinder at the drill");
    mesh.cylinder_hole_pick(MeshHit {
        part: MeshPart::Face(face),
        point,
        normal: outward,
    })
    .unwrap()
    .unwrap()
}
#[test]
fn maker_end(){
for end in [false,true]{let mut doc=Document::new();let c=cylinder(&mut doc,12.,40.);let mut engine=MeshEngine::new();
let source=if end {let tool=doc.add(ShapeKind::Box);doc.set_shape(tool,Shape::Box{width:40.,height:10.,depth:40.});doc.set_position(tool,[0.,-19.,0.]);doc.combine(solid_model::CombineMode::Cut,&[c,tool]).unwrap()}else{c};
let stock=build(&mut engine,&doc,source);let p=pick(&stock,[12.,-5.,0.],[1.,0.,0.]);let h=doc.hole_on_cylinder(source,p,2.).unwrap();
println!("GUIDE before {:?}",doc.cylinder_hole_guide(h,&stock).unwrap().rays);
cycle(&mut doc,&[source],if end{"CYLEND"}else{"CYLMAKER"},|d|{if d.item(h).is_some(){let stock=build(&mut engine,d,c); println!("GUIDE after {:?} body={:?}",d.cylinder_hole_guide(h,&stock).map(|g|g.rays),engine.build(&d.tagged_solid_of(h).unwrap()).map(|m|m.volume));}});
}
}
}
mod intersect {
use super::cycle;
use solid_model::{Document,ShapeKind,CombineMode};

#[test]
fn placed_tool(){
let mut d=Document::new();let a=d.add(ShapeKind::Box);let t=d.add(ShapeKind::Cylinder);d.set_position(t,[2.,0.,0.]);let i=d.combine(CombineMode::Intersect,&[a,t]).unwrap();d.set_position(i,[50.,0.,0.]);
println!("INTERSECT tool before={:?}",d.world_matrix(t));cycle(&mut d,&[a],"INTERSECT",|d|println!("INTERSECT tool after={:?} visible={}",d.world_matrix(t),d.item(t).unwrap().visible));
}
}
