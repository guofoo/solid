// Stock builders and name formatting from repeattoggle1_probe.rs (stage 1 evidence)
#![allow(unused)]
use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, Outline, PickName, Plane, Plane3,
    Segment, SurfaceName, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind,
    PlaneFace, PlaneSupport, ReferencePlane,
};
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn build_exact(engine: &mut MeshEngine, doc: &Document, root: ItemId) -> Arc<Mesh> {
    let hb = doc.build_history(root, engine, &|| false).expect("history");
    for (id, row) in &hb.rows {
        assert!(row.failure.is_none(), "row {id} failed: {:?}", row.reason());
    }
    hb.rows[&root].mesh.clone().expect("mesh")
}
fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [pt[0] - fr.position[0], pt[1] - fr.position[1], pt[2] - fr.position[2]];
    [
        d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
        d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
    ]
}

fn fmt_surf(s: &SurfaceName) -> String {
    let mut out = format!("{}:{}", s.item, s.role);
    if let Some(c) = s.curve {
        out.push_str(&format!("#c{c}"));
    }
    if !s.parents.is_empty() {
        let ps: Vec<String> = s.parents.iter().map(fmt_surf).collect();
        out.push('[');
        out.push_str(&ps.join(","));
        out.push(']');
    }
    out
}

fn fmt_pick(p: &PickName) -> String {
    let fs: Vec<String> = p.faces.iter().map(fmt_surf).collect();
    if p.ends.is_empty() {
        fs.join("|")
    } else {
        let es: Vec<String> = p
            .ends
            .iter()
            .map(|e| e.iter().map(fmt_surf).collect::<Vec<_>>().join(","))
            .collect();
        format!("{}({};{})", fs.join("|"), es.join("/"), p.split_junction)
    }
}

fn make_plate(doc: &mut Document, h: f64) -> ItemId {
    let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
    doc.extrude(s, h).unwrap()
}

fn boss_at(doc: &mut Document, engine: &mut MeshEngine, cx: f64, cy: f64) -> (ItemId, ItemId) {
    let plate = make_plate(doc, 10.);
    let m = build_exact(engine, doc, plate);
    let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(top).unwrap();
    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
    doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [cx, cy, 10.]), size: [10., 10.] }).unwrap();
    let (u, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
    (plate, u)
}

#[derive(Clone, Copy, Debug)]
enum Stock {
    Boss,
    Pocket,
    Hole,
    Rib,
    WholeBody,
}
struct StockGeom {
    body: ItemId,
    rep_face: (P3, P3),
    rep_edge: P3,
    rep_edge2: Option<(P3, P3)>,
    rest_face: Option<(P3, P3)>,
    rest_edge: Option<P3>,
    rest_edge2: Option<P3>,
    between_edge: Option<P3>,
    between_edge2: Option<P3>,
    between_hole_pt: Option<P3>,
}

fn make_stock(doc: &mut Document, engine: &mut MeshEngine, stock: Stock) -> StockGeom {
    match stock {
        Stock::Boss => {
            let (_, body) = boss_at(doc, engine, -20., -15.);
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
            }
        }
        Stock::Pocket => {
            let plate = make_plate(doc, 20.);
            let m = build_exact(engine, doc, plate);
            let top = m.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
            let (name, grid, plane) = m.sketch_support(top).unwrap();
            let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let sk = doc.add_sketch(plane);
            doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
            doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [-20., -15., 20.]), size: [10., 10.] }).unwrap();
            let (body, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -8.).unwrap();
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
            }
        }
        Stock::Hole => {
            let plate = make_plate(doc, 20.);
            let m = build_exact(engine, doc, plate);
            let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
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
            }
        }
        Stock::Rib => {
            let plate = make_plate(doc, 10.);
            let sk = doc.add_sketch_placed(Plane::Xz, [0., -15., 0.], [0.; 3]).unwrap();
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
            }
        }
        Stock::WholeBody => {
            let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
            doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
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
            }
        }
    }
}
fn folder()->PathBuf{std::env::var_os("D").unwrap().into()}
fn main(){
 let mut e=MeshEngine::new();
 let mut d=Document::new();
 let (_,b)=boss_at(&mut d,&mut e,-20.,-15.);
 std::fs::write(folder().join("seed.solid.unchecked"),d.to_json()).unwrap();
 let mut short=Document::new();boss_at(&mut short,&mut e,-8.,0.);
 std::fs::write(folder().join("near.solid.unchecked"),short.to_json()).unwrap();
 match std::env::args().nth(1).as_deref(){Some("trace")=>trace(),Some("wide")=>wide(),_=>{}}
 if std::env::args().nth(1).as_deref()==Some("mirror"){mirror();}
}
const ROWS:[&str;9]=["Extrude","Cut","Hole","Points","Up","Plane","Fillet","Chamfer","Shell"];
fn later(d:&mut Document,m:&Arc<Mesh>,b:u64,p:P3,edge:P3,r:&str)->Option<(u64,String)> {
 let normal=[0.,0.,1.];
 if matches!(r,"Fillet"|"Chamfer"){
   let n=m.edge_name_at(m.edge_at(edge)? as usize,edge)?;
   let id=if r=="Fillet"{d.fillet(b,0.4,vec![edge])?}else{d.chamfer(b,0.4,vec![edge])?};
   d.set_pick_names(id,vec![Some(n.clone())]);return Some((id,fmt_pick(&n)))
 }
 let f=m.face_at(p,normal)? as usize;
 let mut n=m.face_name(f)?.clone();
 let at=FacePick{point:p,normal};
 let root=match r{
  "Hole"|"Shell"=>{
   let id=if r=="Hole"{
    let (pt,a)=m.anchored_hole_entry(&n,at)?;n=a;
    let h=HolePlacement::new(m,solid_engine::placement_matrix([0.;3],[0.;3]),pt,Some(&n))?;
    let _=h.centre_coordinates();
    let _=HolePlacement::on_piece(m,solid_engine::placement_matrix([0.;3],[0.;3]),f,p,pt,Some(&n));
    d.hole(b,1.,Some(2.),pt)?
   }else{d.shell(b,0.4,Some(at))?};
   d.set_pick_names(id,vec![Some(n.clone())]); id
  }
  "Up"=>{
   let s=d.add_sketch_placed(Plane::Xy,[0.,0.,-2.],[0.;3])?;
   d.try_sketch_add(s,Outline::Rect{center:[p[0],p[1]],size:[1.,1.]}).ok()?;
   let (id,_)=d.extrude_on_body(CombineMode::Union,b,s,5.).ok()?;
   d.set_extrusion_end(id,ExtrusionEnd::UpToFace,Some(n.clone())).ok()?;id
  }
  _=>{
   let (name,grid,plane)=m.sketch_support(f)?;
   let fr=m.resolve_sketch_plane(&name,&grid,plane).ok()?;
   let s=if r=="Plane"{
    let pid=d.add_reference_plane(ReferencePlane{support:PlaneSupport::Face(PlaneFace{target:b,grid,plane}),offset:3.},vec![name]).ok()?;
    d.add_sketch_on_plane(pid)?
   }else{
    let s=d.add_sketch(plane);d.attach_sketch(s,b,name,grid,plane,(fr.position,fr.rotation)).ok()?;s
   };
   let center=to_local(fr,p);
   if r=="Points"{
    d.sketch_add_point(s,center,&[]).ok()?;
    d.hole_at_sketch_points(b,s,Default::default(),1.,Some(2.)).ok()?
   }else{
    d.try_sketch_add(s,Outline::Rect{center,size:[1.,1.]}).ok()?;
    match r{
     "Plane"=>d.extrude(s,2.)?,
     "Cut"=>d.extrude_on_body(CombineMode::Cut,b,s,-2.).ok()?.0,
     _=>d.extrude_on_body(CombineMode::Union,b,s,2.).ok()?.0
    }
   }
  }
 };Some((root,fmt_pick(&n)))
}
// signed tetrahedra of the displayed facets and a vertical line through the picked opening
fn integrate(m:&Mesh,p:P3)->(f64,P3,Vec<f64>){
 let mut v=0.;let mut q=[0.;3];let mut hits=vec![];
 for t in m.indices.chunks_exact(3){
  let [a,b,c]=[0,1,2].map(|i|m.positions[t[i] as usize].map(f64::from));
  let cross=|u:P3,w:P3|u[0]*w[1]-u[1]*w[0];
  let dv=(a[2]*cross(b,c)+b[2]*cross(c,a)+c[2]*cross(a,b))/6.;
  v+=dv;for j in 0..3{q[j]+=dv*(a[j]+b[j]+c[j])/4.;}
  let r=|u:P3|[u[0]-p[0],u[1]-p[1],0.];
  let w=[cross(r(b),r(c)),cross(r(c),r(a)),cross(r(a),r(b))];
  let s:f64=w.iter().sum();
  if s.abs()>1e-10 && w.iter().all(|x|x/s>=-1e-7){hits.push((w[0]*a[2]+w[1]*b[2]+w[2]*c[2])/s);}
 }
 hits.sort_by(f64::total_cmp);hits.dedup_by(|a,b|(*a-*b).abs()<1e-5);
 (v,q,hits)
}
fn diff(m:&Mesh,base:Option<&Mesh>,p:P3)->String{
 let (v,q,h)=integrate(m,p);let (u,b,_)=base.map(|x|integrate(x,p)).unwrap_or_default();
 let pt=[0,1,2].map(|j|(q[j]-b[j])/(v-u));
 format!("{:.7}\t{:.6?}\t{:.5?}",v-u,pt,h)
}
fn eval(e:&mut MeshEngine,d:&Document,b:u64)->(Option<Arc<Mesh>>,String){
 let h=d.build_history(b,e,&||false).unwrap();
 let mut faults=h.rows.iter().filter_map(|(id,r)|r.reason().map(|s|format!("{id} {s}"))).collect::<Vec<_>>();
 faults.sort();
 (h.rows.get(&b).and_then(|r|r.mesh.clone()),faults.join(" | ").replace(['\t','\n']," "))
}
fn states(e:&mut MeshEngine,mut d:Document,b:u64,src:u64,p:P3,edge:P3,key:&str,changes:&[&str],mut edit:impl FnMut(&mut Document,&str)->P3){
 let (m,err)=eval(e,&d,b);
 if m.is_none()||!err.is_empty(){eprintln!("INPUT {key} {err}");return}
 let m=m.unwrap();
 for r in ROWS{
  let mut doc=Document::from_json(&d.to_json()).unwrap();
  let Some((root,n))=later(&mut doc,&m,b,p,edge,r) else{eprintln!("NO PICK {key} {r} {p:?} {edge:?}");continue};
  let mut made=String::new();
  for &change in changes{
    if change!="made"&&change!="back"&&change!="resume"{doc=Document::from_json(&made).unwrap();}
    let want=edit(&mut doc,change);
    if change=="made"{made=doc.to_json();}
    let (base,err)=eval(e,&doc,if doc.item(b).is_some(){b}else{src});
    let (res,mut why)=eval(e,&doc,root);
    if !err.is_empty()&&why.is_empty(){why=err}
    let base=base.unwrap();
    let mut details="NA\tNA\tNA\tNA\tNA".to_string();
    if let Some(ref out)=res{
      details=format!("{}\t{:.8}\t{}",out.exact,out.volume,diff(out,if r=="Plane"{None}else{Some(&base)},want));
      if let Some(c)=&out.combination{if c.separate_pieces||c.unchanged_tool.is_some()||c.split_pieces.is_some()||c.ineffective_copy{why.push_str(&format!(" WARN {c:?}"));}}
      if !out.left_out.is_empty(){eprintln!("LEFT {key} {r} {change} {:?}",out.left_out)}
    }
    let tool=if let Kind::Combine{inputs,..}=&doc.item(root).unwrap().kind{
      eval(e,&doc,inputs[1]).0.map(|x|format!("{:.6?}",x.centre)).unwrap_or_default()
    }else{String::new()};
    if matches!(r,"Extrude"|"Cut"|"Points"|"Plane"|"Hole") && !matches!(change,"made"|"back"|"resume"|"remove"|"suppress") && !(change=="count2"&&key.ends_with("2")) {
      let mut fresh=Document::from_json(&d.to_json()).unwrap();
      edit(&mut fresh,change);
      if let Some((id,n2))=later(&mut fresh,&base,b,want,edge,r){
        let (control,why2)=eval(e,&fresh,id);
        let result=control.as_ref().map(|x|format!("{}\t{:.8}\t{}",x.exact,x.volume,diff(x,if r=="Plane"{None}else{Some(&base)},want))).unwrap_or_default();
        eprintln!("FRESH\t{key}\t{r}\t{change}\t{}\t{result}\t{why2}",n==n2);
        if r=="Plane" && (change=="toggle"||change=="small"||change=="innerOff"){
          for (tag,obj) in [("initial",&m),("changed",&base)]{
            let text=format!("{obj:?}");let raw=text.split("item_frames: ").nth(1).unwrap().split(", face_names:").next().unwrap();
            eprintln!("FRAMES\t{key}\t{change}\t{tag}\t{n}\t{raw}");
          }
        }
      }else{eprintln!("MISSED {key} {r} {change}")}
    }
    let section=if matches!(r,"Fillet"|"Chamfer"){
      let ep=[edge[0]-0.1,edge[1],edge[2]];
      res.as_ref().map(|x|format!("{:.6?}",integrate(x,ep).2)).unwrap_or_default()
    }else{String::new()};
    println!("{key}\t{r}\t{change}\t{p:?}\t{edge:?}\t{want:?}\t{n}\t{:.8}\t{details}\t{tool}\t{section}\t{why}",base.volume);
  }
 }
}
fn mirror(){
 use Stock::*;
 for s in [Boss,Pocket,Hole,Rib,WholeBody]{
 for w in [false,true]{
 for cut in [false,true]{
 for keep in [true,false]{
 let mut e=MeshEngine::new();let mut d=Document::new();let g=make_stock(&mut d,&mut e,s);
 let off=if cut{if matches!(s,WholeBody){-16.}else if w{40.}else{-18.}}else if w{60.}else{0.};
 let key=format!("{s:?}\t{w}\t{cut}\t{keep}");
 let Some(b)=d.mirror_with_mode(g.body,Plane3::Yz,off,keep,w)else{eprintln!("NO MODE {key}");continue};
 let mut p=g.rep_face.0;p[0]=2.*off-p[0];
 let mut edge=p;edge[0]+=match s{Rib=>4.,WholeBody=>8.,_=>5.};
 if cut&&!w{p[0]+=2.5;}
 states(&mut e,d,b,g.body,p,edge,&key,&["made","toggle","back"],|d,c|{
 if c!="made"{assert!(d.set_mirror(b,Plane3::Yz,off,if c=="back"{keep}else{!keep}));}p});
 }}}}
}
fn trace(){
 for label in ["before","away","after","made","moved","live"]{
  let mut e=MeshEngine::new();
  let d=Document::from_json(&std::fs::read_to_string(folder().join(format!("{label}.solid.unchecked"))).unwrap()).unwrap();
  let m=build_exact(&mut e,&d,6);
  let a=d.sketch_attachment(7).unwrap();
  let n=d.item(7).unwrap().pick_names[0].as_ref().unwrap();
  let f=m.resolve_sketch_plane(n,&a.grid,Plane::Xy).unwrap();
  let text=format!("{m:?}");let raw=text.split("item_frames: ").nth(1).unwrap().split(", face_names:").next().unwrap();
  let out=build_exact(&mut e,&d,9);
  let x=build_exact(&mut e,&d,8);
  println!("{label} {:?} {}\nMesh.item_frames={raw}\n{:?} -> {f:?} axes={:?}\nExtrude bounds {:?} mass centre {:?}; Union volume={} diff={} report={:?}",d.item(6).unwrap().kind,fmt_pick(n),a.grid,f.axes(),x.exact_bounds,x.centre,out.volume,diff(&out,Some(&m),[5.,0.,20.]),out.combination);
 }
}
fn wide(){
 for rep in ["Linear","Circular","MirrorOn","MirrorOff","Nested"]{
 for i in 1..=if matches!(rep,"Linear"|"Circular"){2}else{1}{
 let mut e=MeshEngine::new();let mut d=Document::new();let (_,mut src)=boss_at(&mut d,&mut e,-20.,-15.);
 let mut p=[20.,-15.,20.];let mut ed=[25.,-15.,20.];let mut inner=0;
 let pat=|count,spacing,axis,center|if rep=="Linear"{PatternKind::Linear{axis,spacing,count}}else{PatternKind::Circular{axis:Axis::Z,center,angle:180.,count}};
 let keep=rep!="MirrorOff";
 let choices:&[&str];let k=i as f64;
 let b=if matches!(rep,"Linear"|"Circular"){
   choices=&["made","count4","count2","pitch","axis","small","whole","suppress","resume","remove"];
   if rep=="Linear"{p[0]=-20.+20.*k;ed[0]=p[0]+5.;}
   else if i==1{p=[15.,-20.,20.];ed=[15.,-15.,20.];}
   else{p=[20.,15.,20.];ed=[15.,15.,20.];}
   let id=d.pattern(src,pat(3,20.,Axis::X,[0.;3])).unwrap();
   if d.item(id).unwrap().kind.whole_body()==Some(true){assert!(d.set_whole_body(id,false))}id
 }else{
  if rep=="Nested"{
   inner=d.mirror_with_mode(src,Plane3::Xz,0.,true,false).unwrap();src=inner;p[1]=15.;ed[1]=15.;
   choices=&["made","outerOff","innerOff","innerOffset","offset","small"];
  }else{choices=&["made","offset","plane","small","whole","suppress","resume","remove"];}
  d.mirror_with_mode(src,Plane3::Yz,0.,keep,false).unwrap()
 };
 states(&mut e,d,b,src,p,ed,&format!("{rep}\t{i}"),choices,|d,c|{
 let mut a=p;let mut change=|axis,count,spacing,center,angle:f64|{
   let mut pat=pat(count,spacing,axis,center);
   if let PatternKind::Circular{angle:ref mut v,..}=pat{*v=angle;}
   assert!(d.set_pattern(b,pat));
   if rep=="Circular"{
    let t=(angle*k/(count-1) as f64).to_radians();
    let (x,y)=(-20.-center[0],-15.-center[1]);
    a=[center[0]+x*t.cos()-y*t.sin(),center[1]+x*t.sin()+y*t.cos(),20.];
   }else{a=[-20.,-15.,20.];a[if matches!(axis,Axis::X){0}else{1}]+=k*spacing;}
 };
 match c{
 "made"=>{},
 "whole"=>assert!(d.set_whole_body(b,true)),
 "count4"=>change(Axis::X,4,20.,[0.;3],180.),
 "count2"=>change(Axis::X,2,20.,[0.;3],180.),
 "pitch"=>change(Axis::X,3,30.,[0.;3],120.),
 "small" if matches!(rep,"Linear"|"Circular")=>change(Axis::X,3,21.,[1.,0.,0.],180.),
 "small"=>{assert!(d.set_mirror(b,Plane3::Yz,1.,keep));a[0]+=2.;},
 "axis"=>change(Axis::Y,3,20.,[8.,0.,0.],180.),
 "suppress"|"resume"=>assert!(d.set_suppressed(b,c=="suppress")),
 "remove"=>assert!(d.release(b)),
 "offset"=>{assert!(d.set_mirror(b,Plane3::Yz,6.,keep));a[0]+=12.;},
 "plane"=>{assert!(d.set_mirror_plane(b,Plane3::Xz,0.,keep));a=[-20.,15.,20.];},
 "outerOff"=>assert!(d.set_mirror(b,Plane3::Yz,0.,false)),
 "innerOff"=>assert!(d.set_mirror(inner,Plane3::Xz,0.,false)),
 "innerOffset"=>{assert!(d.set_mirror(inner,Plane3::Xz,6.,true));a[1]+=12.;},
 _=>unreachable!()
 };a
 });
 }}
}
