use solid_engine::{MeshEngine,Mesh,Solid,Plane,Outline,FacePick,exact_cost,Bounded,shown_step};
use solid_model::{Document,ItemId,Kind,CombineMode};
use std::{time::Duration,fs::File,io::{BufWriter,Write}};
fn box_at(d:&mut Document,x:f64,y:f64,z:f64,w:f64,b:f64,h:f64)->ItemId{
 let sk=d.add_sketch(Plane::Xy);
 d.sketch_add(sk,Outline::Rect{center:[x+w/2.,y+b/2.],size:[w,b]}).unwrap();
 let id=d.extrude(sk,h).unwrap();
 if z!=0. {d.set_position(id,[0.,0.,z]);}
 id
}
fn body(case:&str,round:bool,s:f64)->Solid{
 let mut d=Document::new();
 let base=box_at(&mut d,0.,0.,0.,30.,8.,20.);
 let stock=match case{
 "pocket"=>{let tool=box_at(&mut d,12.,1.,1.,6.,4.,22.);d.combine(CombineMode::Cut,&[base,tool]).unwrap()},
 "join"|"rib"|"slot"=>{
 let (x,z)=if case=="slot"{(-1.,1.)}else{(12.,0.5)};
 let tool=box_at(&mut d,x,1.,z,18.-x,4.,22.);
 let cut=d.combine(CombineMode::Cut,&[base,tool]).unwrap();
 match case{
 "join"=>{let floor=box_at(&mut d,11.,0.75,0.25,8.,4.5,0.75);d.combine(CombineMode::Union,&[cut,floor]).unwrap()},
 "rib"=>{let sketch=d.add_sketch(Plane::Yz); d.set_position(sketch,[15.,0.,0.]);
 d.sketch_add_path(sketch,[-1.,1.],&[solid_engine::Segment::Line{to:[-1.,5.]}],&[]).unwrap();
 d.commit_built_section(d.revision(),&Kind::Rib{source:cut,sketch,thickness:4.,flipped:false}).unwrap()},
 _=>cut
 }},
 "shell"=>d.shell(base,1.,None).unwrap(),
 "front"=>d.hole(base,2.,None,FacePick{point:[15.,0.,3.],normal:[0.,-1.,0.]}).unwrap(),
 "axial"=>d.hole(base,2.*2f64.sqrt(),None,FacePick{point:[0.,2.,2.],normal:[-1.,0.,0.]}).unwrap(),
 name=>{
 let mut spec=solid_model::HoleSpec::default();
 let shaft=matches!(name,"Simple"|"Tapped");
 let (diam,depth,at)=if shaft{(2.,19.,FacePick{point:[15.,2.,20.],normal:[0.,0.,1.]})}else{
 spec.shape=match name{
 "Countersink"=>solid_model::HoleShape::Countersink{diameter:2.*2f64.sqrt(),angle:90.},
 "Counterbore"=>solid_model::HoleShape::Counterbore{diameter:2.*2f64.sqrt(),depth:2.},
 _=>panic!()};
 (1.,8.,FacePick{point:[0.,2.,2.],normal:[-1.,0.,0.]})};
 spec.tapped=name=="Tapped";
 let h=d.hole(base,diam,Some(depth),at).unwrap();
 d.set_hole_spec(h,spec,diam,Some(depth));h
 }
 };
 // Independent reference constructed with ordinary model commands, on the restored baseline.
 assert!(!round);
 let sk=d.add_sketch(Plane::Yz);
 let pt=[1.,-1.];
 d.sketch_add(sk,Outline::Path{start:pt,segments:vec![
 solid_engine::Segment::Line{to:[1.,s+1.]},
 solid_engine::Segment::Line{to:[-s-1.,-1.]},
 solid_engine::Segment::Line{to:pt}]}).unwrap();
 let tool=d.extrude(sk,32.).unwrap();
 d.set_position(tool,[-1.,0.,0.]);
 let id=d.combine(CombineMode::Cut,&[stock,tool]).unwrap();
 d.tagged_solid_of(id).unwrap()
}
fn show(b:Bounded,span:Option<f64>)->String{
 b.readable(span).map(|x|if x.abs()<solid_engine::SMALLEST_LENGTH{"0".into()}else{
 (if x.abs()<0.0005{format!("{x:.6}")}else{format!("{x:.3}")}).trim_end_matches('0').trim_end_matches('.').to_owned()
 }).unwrap_or("—".into())
}
fn measure(m:&Mesh,miss:f64)->String{
 let v=m.shown_volume(miss);let a=m.shown_area(miss);let (c,e)=m.shown_centre(miss);
 let reach=c.into_iter().map(f64::abs).fold(0.,f64::max);
 let mut cols=Vec::new();
 for (i,b) in [v,a].into_iter().chain(c.map(|value|Bounded{value,error:e+f64::EPSILON*(value.abs()+4.*reach)})).enumerate(){
 let span=if i<2{None}else if m.exact{Some(f64::INFINITY)}else{Some(m.shown_span(std::array::from_fn(|j|if i==j+2{1.}else{0.})))};
 cols.push(format!("{}\t{}\t{}\t{}",b.value,b.error,shown_step(b.error),show(b,span)));
 }
 cols.join("\t")
}
fn one(case:&str,round:bool,g:f64,s:f64,tri:bool){
 let solid=body(case,round,s);
 let mut engine=if tri{MeshEngine::mesh_only()}else{MeshEngine::new()};
 let (res,cost)=exact_cost(||engine.build_within(&solid,Duration::from_secs(120)));
 let key=format!("{}-{}-{g:.5}-{}",case,if round{"fillet"}else{"chamfer"},if tri{"mesh"}else{"final"});
 print!("{key}\t{case}\t{round}\t{g}\t{s}\t{}\t",cost.cpu.as_micros());
 match res{
 Err(e)=>println!("refused\t{}",e.to_string().replace(['\n','\t']," ")),
 Ok(m)=>{
 let mut out=BufWriter::new(File::create(format!("{}/{}.facets",std::env::var("OUT").unwrap(),key)).unwrap());
 for (face,t) in m.face_triangles(){
 write!(out,"{}",face).unwrap();
 for j in t{for x in j{write!(out," {}",x as f64).unwrap();}}
 writeln!(out).unwrap();
 }
 println!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}",if m.exact{"exact"}else{"about"},m.approximation_reason().unwrap_or("-").replace(['\n','\t']," "),m.face_info.len(),m.edge_info.len(),m.indices.len()/3,m.volume,m.area,m.centre,measure(&m,0.));
 }
 }
}
fn g_diag()->bool{std::env::var("DIAG").is_ok()}
fn tracked(){
 println!("file\tid\ttype\troute\trawV\tV\tdV\tstepV\twriteV\treason\tcpu_us");
 let files=std::fs::read_to_string(format!("{}/{}",std::env::var("D").unwrap(),if std::env::args().nth(1).unwrap()=="bench"{"bench.txt"}else{"parts.txt"})).unwrap();
 for file in files.lines(){
 let d=match Document::open(std::path::Path::new(file)){Ok(x)=>x,Err(e)=>{eprintln!("{file} open: {e}"); continue}};
 let cham=d.items().iter().any(|i|matches!(i.kind,Kind::Chamfer{..}));
 let fil=d.items().iter().any(|i|matches!(i.kind,Kind::Fillet{..}));
 if !cham&&!fil{continue}
 for item in d.roots().into_iter().filter(|i|i.is_body()){
 let solid=d.tagged_solid_of(item.id).unwrap();
 let (res,t)=exact_cost(||MeshEngine::new().build_within(&solid,Duration::from_secs(120)));
 print!("{file}\t{}\t{}\t",item.id,if cham&&fil{"both"}else if cham{"C"}else{"F"});
 match res{
 Ok(m)=>println!("{}\t{}\t{}\t{}\t{}",if m.exact{"exact"}else{"about"},m.volume,measure(&m,d.sketch_miss(item.id)).split('\t').take(4).collect::<Vec<_>>().join("\t"),m.approximation_reason().unwrap_or("-").replace(['\n','\t']," "),t.cpu.as_micros()),
 Err(e)=>println!("refused\t-\t-\t-\t-\t-\t{}\t{}",e.to_string().replace(['\n','\t']," "),t.cpu.as_micros())
 }
 }
 }
}
fn main(){
 let mode=std::env::args().nth(1).unwrap();
 if mode=="tracked"||mode=="bench"{return tracked()}

 print!("key\tcase\tround\tg\ts\tcpu_us\troute\treason\tF\tE\ttriangles\trawV\trawA\trawC");
 for v in ["V","A","X","Y","Z"]{print!("\t{v}\td{v}\tstep{v}\twrite{v}");}println!();
 if mode=="class"||mode=="front"||mode=="below"{
 let mut cases=vec!["pocket","axial","slot","shell","join","rib"];
 cases.extend(solid_model::HoleKind::ALL.map(|k|k.label()));
 if mode=="front"{cases=vec!["front"];}
 for case in cases{for round in [false]{
 let reach=if round&&case!="front"{2.+2f64.sqrt()}else{2.};
 for &g in if mode=="front"{&[-0.00001,0.,0.00001,0.001,0.1,1.][..]}else if mode=="below"{if case=="rib"{&[-1.1][..]}else{&[-0.1][..]}}else{&[0.,0.001,0.1,1.][..]}{
 eprintln!("{case} {round} {g}");
 one(case,round,g,reach+g,false);
 }
 }} return
 }
 for g in [-0.1,0.,0.00001,0.001,0.01,0.1,0.5,1.,2.,3.,4.]{for tri in [false]{one("pocket",false,g,2.+g,tri);}}
}
