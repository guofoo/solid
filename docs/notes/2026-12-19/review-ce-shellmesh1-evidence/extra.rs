use solid_engine::*;
use solid_model::{Document,Kind,ShapeKind,Axis,PatternKind,CombineMode};
use std::{fs,path::Path,collections::HashMap};
fn pick(point:P3,normal:P3)->FacePick { FacePick{point,normal} }
fn basis(i:usize)->P3 {let mut p=[0.;3]; p[i/2]=if i%2==1{1.}else{-1.};p}
fn picks(size:P3,center:P3,faces:&[usize])->Vec<FacePick>{
 faces.iter().map(|&i|{let n=basis(i);let mut p=[size[0]/10.,center[1]-size[1]/24.,size[2]/6.]; p[i/2]=center[i/2]+n[i/2]*size[i/2]/2.;pick(p,n)}).collect()
}
fn shell(s:Solid,t:f64,open:Vec<FacePick>)->Solid {Solid::Shell{solid:s.into(),thickness:t,open}}
fn rect(size:P2)->Outline{ Outline::Rect{center:[0.;2],size} }
fn loft(w:f64,h:f64,d:f64,angle:f64,circle:bool)->Solid{
 Solid::Loft{sections:[0.,h/2.,h].map(|y|ProfileSection{frame:SketchFrame{plane:Plane::Xz,position:[0.,y,0.],rotation:[if y==h{angle}else{0.},0.,0.]},profile:Profile{outlines:vec![if circle{Outline::Circle{center:[0.;2],radius:w/2.}}else{rect([w,d])}]}}).to_vec()}
}
fn sub(a:P3,b:P3)->P3{std::array::from_fn(|i|a[i]-b[i])}
fn cross(a:P3,b:P3)->P3{std::array::from_fn(|i|a[(i+1)%3]*b[(i+2)%3]-a[(i+2)%3]*b[(i+1)%3])}
fn dot(a:P3,b:P3)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn stats(m:&Mesh,center:P3,detail:bool)->String{
 let mut edges=HashMap::new();let mut v=0.;let mut a=0.;let mut planes=Vec::new();
 for (_,p) in m.face_triangles(){
 let n=cross(sub(p[1],p[0]),sub(p[2],p[0]));let area=dot(n,n).sqrt()/2.;
 a+=area;v+=dot(sub(p[0],center),n)/6.;
 let key=p.map(|q|q.map(|x|if x==0.{0}else{x.to_bits()}));
 for i in 0..3{let (u,w)=(key[i],key[(i+1)%3]);let count=edges.entry((u.min(w),u.max(w))).or_insert([0,0]); count[usize::from(u<w)]+=1;}
 if detail {let i=(0..3).max_by(|&i,&j|n[i].abs().total_cmp(&n[j].abs())).unwrap();
 planes.push(format!("{},{},{},{},{}",2*i+usize::from(n[i]>0.),p[0][i],p[1][i],p[2][i],area));}
 }
 format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",m.exact,m.volume,m.area,m.indices.len()/3,edges.values().filter(|x|**x!=[1,1]).count(),v,a,planes.join("|"))
}
fn run(id:&str,s:&Solid,center:P3,detail:bool){
 if std::env::args().nth(1).unwrap()=="command"{
 let mut engine=MeshEngine::for_command();
 let r=engine.build(s).map(|m|stats(&m,center,false)).unwrap_or_else(|e|format!("ERR\t{}",e.message));println!("{id}\tcommand\t{r}");return
 }
 if std::env::args().nth(1).unwrap()=="display"{
 if !["plate","tube","corner","bands2","rotated","L2","U2","hole2","neck1","neck2"].contains(&id){return}
 for (route,mut engine) in [("preview",MeshEngine::mesh_only()),("final",MeshEngine::new())]{
 let m=engine.build_within(s,std::time::Duration::from_secs(15)).unwrap();let mut v=0.;let mut a=0.;
 for tri in m.indices.chunks_exact(3){
 let [x,y,z]=[0,1,2].map(|j|m.positions[tri[j] as usize].map(f64::from));
 let n=cross(sub(y,x),sub(z,x)); v+=dot(sub(x,center),n)/6.; a+=dot(n,n).sqrt()/2.;
 }
 println!("{id}\t{route}\t{}\t{}\t{v}\t{a}",m.volume,m.area);
 }return
 }
 for (route,mut engine) in [("preview",MeshEngine::mesh_only()),("final",MeshEngine::new())] {
 let r=engine.build_within(s,std::time::Duration::from_secs(15)).map(|m|{
 let v=m.shown_volume(0.);let a=m.shown_area(0.);
 format!("{}\t{}\t{}\t{}\t{}",stats(&m,center,detail),v.shown(),shown_step(v.error),a.shown(),shown_step(a.error))
 }).unwrap_or_else(|e|format!("ERR\t{}",e.message));println!("{id}\t{route}\t{r}");
 }
}
fn matrix(){
 for l in fs::read_to_string("engineer-stage2_direct.tsv").unwrap().lines().skip(1){
 let fields:Vec<_>=l.split('\t').collect(); if fields[3]!="triangle" || fields[2]=="-"{continue}
 let id=fields[0];let (tag,kt)=id.split_once('K').unwrap();let (k,t)=kt.split_once('T').unwrap();let k:f64=k.parse().unwrap();let t:f64=t.parse().unwrap();
 let size=[20.*k,24.*k,12.*k];let mut c=[0.;3];let stock=if tag.starts_with("box"){Solid::Box{size}}else{c[1]=12.*k;loft(size[0],size[1],size[2],0.,false)};
 let count=if tag.ends_with('3'){3}else{2};
 run(id,&shell(stock,t,picks(size,c,&[3,2,1][..count])),c,true);
 }
}
fn path(points:&[P2])->Outline{Outline::Path{start:points[0],segments:points[1..].iter().map(|&to|Segment::Line{to}).collect()}}
fn prism(outlines:Vec<Outline>)->Solid{Solid::Extrude{profile:Profile{outlines},plane:Plane::Xy,height:10.,both:false}}
fn sides(){
 let size=[40.,20.,30.];let stock=Solid::Box{size};let c=[0.;3];
 for (label,faces) in [("all",&[0,1,2,3,4,5][..]),("plate",&[0,1,3,4,5]),("tube",&[2,3]),("corner",&[1,3,5]),("duplicate",&[1,3,1])]{
 run(label,&shell(stock.clone(),2.,picks(size,c,faces)),c,false);
 }
 let mut bands=picks(size,[0.,10.,0.],&[1,3,1]);bands[0].point[1]=16.;bands[2].point[1]=4.;
 for n in 2..=3{run(&format!("bands{n}"),&shell(loft(40.,20.,30.,0.,false),2.,bands[..n].to_vec()),[0.,10.,0.],false);}
 for t in [9.999999,10.,10.000001,0.000001] {run(&format!("wall{t}"),&shell(stock.clone(),t,picks(size,c,&[1,0])),c,false);}
 for t in [0.01,0.025,0.049,0.05,0.057,0.06,0.1,0.2,0.5,1.] {let b=[1e8,1.2e8,6e7];run(&format!("large{t}"),&shell(Solid::Box{size:b},t,picks(b,c,&[3,2,1])),c,true);}
 let rotation=[17.357,26.10831,54.987654];let pos=[5.,11.,-23.];let tr=placement_matrix(pos,rotation);
 let transform=|p:P3|std::array::from_fn(|i|(0..3).map(|j|tr[i][j]*p[j]).sum::<f64>());
 let rotated=picks(size,c,&[1,3,5]).into_iter().map(|p|pick(sub(transform(p.point),pos.map(|x|-x)),transform(p.normal))).collect();
 run("rotated",&shell(Solid::Placed{solid:stock.clone().into(),position:pos,rotation},2.,rotated),pos,false);
 for deg in [0_f64,1e-13,1e-12,1e-11,1e-9,1e-6,1e-3]{
 let a=deg.to_radians();let dx=20.*a.tan();
 let skew=prism(vec![path(&[[0.,0.],[40.,0.],[40.+dx,20.],[0.,20.]])]);
 run(&format!("skew{deg}"),&shell(skew,2.,vec![pick([5.,5.,10.],basis(5)),pick([5.,5.,0.],basis(4))]),c,false);
 let tilt=loft(40.,20.,30.,deg,false);
 run(&format!("tilt{deg}"),&shell(tilt,2.,vec![pick(c,basis(2)),pick([0.,20.,0.],[0.,a.cos(),a.sin()])]),c,false);
 }
 let shapes=[
 ("L",vec![path(&[[0.,0.],[80.,0.],[80.,20.],[20.,20.],[20.,40.],[0.,40.]])]),
 ("U",vec![path(&[[0.,0.],[40.,0.],[40.,30.],[30.,30.],[30.,10.],[10.,10.],[10.,30.],[0.,30.]])]),
 ("hole",vec![Outline::Rect{center:[20.,15.],size:[40.,30.]},Outline::Rect{center:[20.,15.],size:[10.,10.]}]),
 ("neck",vec![path(&[[0.,0.],[20.,0.],[20.,9.],[30.,9.],[30.,0.],[50.,0.],[50.,20.],[30.,20.],[30.,11.],[20.,11.],[20.,20.],[0.,20.]])])];
 for (name,os) in shapes{for n in 1..=2{
 run(&format!("{name}{n}"),&shell(prism(os.clone()),2.,vec![pick([5.,5.,10.],basis(5)),pick([5.,5.,0.],basis(4))][..n].to_vec()),c,false);}}
}
fn curves(){
 let stock=Solid::Box{size:[40.,20.,30.]};
 let rounded=|n|Solid::Fillet{solid:stock.clone().into(),radius:4.,edges:vec![[-20.,0.,-15.],[20.,0.,-15.],[-20.,0.,15.],[20.,0.,15.]][..n].to_vec()};
 let mut cases=vec![
 ("cylinder",Solid::Cylinder{radius:10.,top_radius:10.,height:20.},10.,-10.,10.),
 ("revolve",Solid::Revolve{profile:Profile{outlines:vec![Outline::Rect{center:[5.,10.],size:[10.,20.]}]},plane:Plane::Xy,angle:360.},20.,0.,10.),
 ("curveLoft",loft(20.,20.,20.,0.,true),20.,0.,10.),
 ("round",rounded(4),10.,-10.,20.),("oneFillet",rounded(1),10.,-10.,20.)];
 if std::env::args().nth(1).unwrap()!="command" {match ImportedBody::from_step_source(&fs::read_to_string("spline.step").unwrap()){Ok(b)=>cases.push(("spline",Solid::Imported(b),128.,0.,10.)),Err(e)=>println!("import error {e:?}")}}
 for (id,s,hi,lo,x) in cases {
 let op=[pick([0.,hi,0.],basis(3)),pick([0.,lo,0.],basis(2)),pick([x,(lo+hi)/2.,0.],basis(1))];
 for n in 1..=3 {run(&format!("{id}{n}"),&shell(s.clone(),2.,op[..n].to_vec()),[0.;3],false);}
 }
 for sag in [1e-7,1e-5,0.001,0.01]{
 let arc=prism(vec![Outline::Path{start:[0.,0.],segments:vec![Segment::Line{to:[40.,0.]},Segment::Line{to:[40.,20.]},Segment::Arc{through:[20.,20.+sag],to:[0.,20.]}]}]);
 let op=[pick([5.,5.,10.],basis(5)),pick([5.,5.,0.],basis(4)),pick([40.,5.,5.],basis(1))];
 for n in 1..=3 {run(&format!("arc{sag}_{n}"),&shell(arc.clone(),2.,op[..n].to_vec()),[0.;3],false);}
 }
}
fn make(lofted:bool,n:usize,op:&str)->Document{
 let mut d=Document::new();
 let base=if !lofted{d.add(ShapeKind::Box)}else{
 let ss=[-10.,0.,10.].map(|y|{let sk=d.add_sketch_placed(Plane::Xz,[0.,y,0.],[0.;3]).unwrap();d.try_sketch_add(sk,rect([40.,30.])).unwrap();sk});
 d.loft(&ss).unwrap()};
 d.set_position(base,[0.;3]);
 let build=|d:&Document,id|MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),std::time::Duration::from_secs(15)).unwrap();
 let before=build(&d,base);let center=std::array::from_fn(|i|(before.max[i]+before.min[i]) as f64/2.);
 let openings:Vec<_>=[3,1,5][..n].iter().map(|&i|{let mut p=center;p[i/2]=before.max[i/2] as f64;pick(p,basis(i))}).collect();
 let names:Vec<_>=openings.iter().map(|p|before.face_name(before.face_at(p.point,p.normal).unwrap() as usize).cloned()).collect();
 let sh=d.shell_faces(base,2.,openings).unwrap();if names.iter().all(Option::is_some){d.set_pick_names(sh,names);}
 if op=="shell" {return d}
 let m=build(&d,sh);
 let p=[center[0],center[1]-8.,center[2]];let e=[center[0]-18.,p[1],center[2]];
 let face=m.face_at(p,basis(3)).unwrap() as usize;
 match op {
 "round"|"bevel"=>{let name=m.edge_name(m.edge_at(e).unwrap() as usize);let id=if op=="round"{d.fillet(sh,1.,vec![e])}else{d.chamfer(sh,1.,vec![e])}.unwrap();if name.is_some(){d.set_pick_names(id,vec![name]);}},
 "hole"|"pattern"|"mirror"=>{let id=d.hole(sh,4.,Some(1.),pick(p,basis(3))).unwrap(); if let Some(name)=m.face_name(face){d.set_pick_names(id,vec![Some(name.clone())]);}
 if op=="pattern"{let row=d.pattern(id,PatternKind::Linear{axis:Axis::X,spacing:55.,count:3}).unwrap();d.set_whole_body(row,true);}
 if op=="mirror"{d.mirror_with_mode(id,Plane3::Yz,30.,true,true).unwrap();}},
 "cut"|"sketch"=>{let sk=if let Some((name,grid,plane))=m.sketch_support(face){
 let fr=m.resolve_sketch_plane(&name,&grid,plane).unwrap();let sk=d.add_sketch(plane);d.attach_sketch(sk,sh,name,grid,plane,(fr.position,fr.rotation)).unwrap();sk
 }else{d.add_face_sketch_placed(Plane::Xz,p,[0.;3],Some((solid_model::FixedFace::Triangles,sh))).unwrap()};
 d.try_sketch_add(sk,rect([4.,4.])).unwrap(); if op=="cut"{d.extrude_on_body(CombineMode::Cut,sh,sk,-1.).unwrap();}else{d.extrude(sk,1.).unwrap();}},
 _=>unreachable!()}
 d
}
fn history(label:&str,d:&Document,detail:bool){
 let mut engine=MeshEngine::new();
 println!("doc\t{label}\t{:?}",d.open_notes());
 for root in d.roots().iter().filter(|i|i.is_body()){
 let h=d.build_history(root.id,&mut engine,&||false).unwrap();
 for i in d.items(){if let Some(r)=h.rows.get(&i.id){
 let mut desc=String::new();
 if let Some(m)=&r.mesh{
 desc=format!("{}\t{:.9}\t{:.9}\t{:?}\t{}",m.exact,m.volume,m.area,m.sketch_frame,m.unheld_ends.len());
 if detail{let mut faces:Vec<_>=m.face_info.iter().map(|f|format!("{:?}@{:.5?}/{:.6}",f.normal.map(|x|x.map(|x|(x*1e6).round() as i64)),f.middle,f.area)).collect();faces.sort();desc+=&format!("\t{faces:?}");}}
 println!("row\t{label}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{desc}",root.id,i.id,i.name,i.suppressed,r.reason(),r.waiting_for);
 }}
 }
}
fn files(generate:bool){
 for l in [false,true]{for n in [2,3]{for op in ["shell","round","bevel","hole","cut","sketch","pattern","mirror"]{
 let name=format!("{}-{n}-{op}.solid",if l{"loft"}else{"box"});let file=Path::new("saved").join(&name);
 if generate{if let Ok(mut d)=std::panic::catch_unwind(||make(l,n,op)){d.save(&file).unwrap();}else{println!("create failed {name}");continue}}
 if !file.exists(){println!("missing {name}");continue}
 let orig=fs::read(&file).unwrap();let mut d=Document::open(&file).unwrap();history(&name,&d,true);
 let copy=Path::new("resaved").join(&name);d.save(&copy).unwrap();println!("bytes\t{name}\t{}\t{}",fs::read(file).unwrap()==orig,fs::read(copy).unwrap()==orig);
 }}}
}
fn scan(root:&str){
 for path in fs::read_to_string("parts").unwrap().lines(){
 let file=Path::new(root).join(path);
 match Document::open(&file){Ok(d)=>{if d.items().iter().any(|i|matches!(i.kind,Kind::Shell{..})){history(path,&d,false)}},Err(e)=>println!("open failed {path} {e}")}
 }
}
fn stress(){
 for k in [1.,4000.,100000.,500000.,1000000.,1500000.,2000000.,2500000.,3000000.,4000000.,5000000.]{
 let b=[20.*k,24.*k,12.*k];let c=[0.,12.*k,0.];
 for t in [0.05,0.057,0.075,0.1,0.125,0.15,0.2,0.25]{
 for (id,f) in [("23",&[3,2][..]),("123",&[3,2,1]),("13",&[3,1]),("135",&[1,3,5]),("01235",&[0,1,2,3,5]),("015",&[0,1,5])]{
 let s=shell(loft(b[0],b[1],b[2],0.,false),t,picks(b,c,f));
 let r=MeshEngine::mesh_only().build(&s).map(|m|stats(&m,c,true)).unwrap_or_else(|e|format!("ERR\t{}",e.message));
 println!("mask{id}K{k}T{t}\tpreview\t{r}");
 }}}
}
fn spline(){
 let b=ImportedBody::from_step_source(&fs::read_to_string("flat.step").unwrap()).unwrap();
 let op=[pick([0.,128.,0.],basis(3)),pick([0.;3],basis(2)),pick([10.,64.,0.],basis(1))];
 for n in 1..=3 {run(&format!("spline{n}"),&shell(Solid::Imported(b.clone()),2.,op[..n].to_vec()),[0.;3],false);}
}
fn main(){let args:Vec<_>=std::env::args().collect();match args[1].as_str(){"command"=>{curves();spline()},"display"=>sides(),"spline"=>spline(),"stress"=>stress(),"matrix"=>matrix(),"sides"=>sides(),"curves"=>curves(),"files"=>files(args[2]=="main"),"scan"=>scan(&args[2]),_=>panic!()}}
