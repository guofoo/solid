use solid_engine::{Solid,ProfileSection,SketchFrame,Profile,P2,Job,DisplayWorker,review_cc3_capture::{self as cap,Raw}};
use std::io::{Write as IoWrite,Read,BufReader,BufWriter};
use std::fs::File;
fn begin(n:&str){println!("BEGIN\t{n}");std::io::stdout().flush().unwrap();}
fn path(v:Vec<P2>)->Outline{Outline::Path{start:v[0],segments:v[1..].iter().map(|&to|Segment::Line{to}).collect()}}
fn box2(w:f64,h:f64)->Vec<P2>{[[-1.,-1.],[1.,-1.],[1.,1.],[-1.,1.]].map(|[x,y]|[x*w/2.,y*h/2.]).to_vec()}
fn spin(v:Vec<P2>,angle:f64)->Vec<P2>{let(s,c)=angle.sin_cos();v.into_iter().map(|[x,y]|[x*c-y*s,x*s+y*c]).collect()}
fn plane(p:Plane,pos:P3,outline:Outline)->ProfileSection{ProfileSection{frame:SketchFrame{plane:p,position:pos,rotation:[0.;3]},profile:Profile{outlines:vec![outline]}}}
fn stock(f:usize,n:usize,lean:f64,p:Plane,centre:P3,k:f64,b:usize)->Solid{
 let fr=SketchFrame{plane:p,position:centre,rotation:[0.;3]};let(u,_,w)=fr.axes();
 let mut sections=Vec::new();
 for i in 0..n{
 let j=i as f64;let d=j/(n-1) as f64;
 let pos=std::array::from_fn(|l|centre[l]+k*(u[l]*lean*j/(n-1) as f64+w[l]*25.*j/(n-1) as f64));
 let r=[10.,8.,6.,5.][i];let a=16.+7.*j;
 let poly=|s:usize,t:f64|(0..s).map(|l|{let (y,x)=(l as f64*std::f64::consts::PI*2./s as f64+t).sin_cos();[r*x,r*y]}).collect::<Vec<_>>();
 let mut native=false;
 let use_rect=|w,h|box2(w,h);
 let circle=f==10||f==8&&i%2==0||f==9&&i%2==1;
 let mut v=match f{
 0|1=>{native=f==0;use_rect(a,a/2.)},
 2=>{native=true;use_rect([40.,30.,20.,20.][i],[20.,20.,20.,30.][i])},
 3=>spin(box2(30.,30.),(20.*j).to_radians()),
 4=>{native=true;box2(20.,10.)},
 5|6=>{let l=if f==5{r}else{10.};vec![[-l,-l],[l,-l],[l,0.],[0.,0.],[0.,l],[-l,l]]},
 7 if i==0=>{let mut v=box2(40.,20.);v.insert(1,[0.,-10.]);v},
 7|8|9|10=>{native=true;let a=if f==7{[40.,20.,16.,12.][i]}else{[20.,20.,16.,12.][i]};box2(a,a)},
 11=>poly(6,if i==1{0.3}else{0.}),
 12=>poly(5,0.17),
 _=>vec![[-11.,-6.],[7.,-6.],[11.,5.],[-8.,5.]].into_iter().map(|[x,y]|[x*(1.+d/2.),y*(1.+d/2.)]).collect(),
 };
 if b&8!=0{for q in &mut v{q[0]= -q[0];}}
 if i==1 && b&2!=0{v.rotate_left(1);native=false}
 if i==1 && b&4!=0{v[1..].reverse();native=false}
 let outline=if circle{Outline::Circle{center:[0.;2],radius:k*if f==10{r}else{[10.,10.,8.,6.][i]}}}
 else if native&&b&8==0{Outline::Rect{center:[0.;2],size:[-2.*v[0][0]*k,-2.*v[0][1]*k]}}
 else{path(v.into_iter().map(|[x,y]|[x*k,y*k]).collect())};
 sections.push(plane(p,pos,outline))
 }
 if b&1!=0{sections.reverse()}Solid::Loft{sections}
}
fn bytes(m:&Raw)->Vec<u8>{
 let mut v=Vec::new();
 for n in [m.0.len(),m.1.len(),m.2.len()]{v.extend((n as u64).to_le_bytes());}
 for p in &m.0{for a in p{v.extend(a.to_le_bytes())}}
 for t in &m.1{for a in t{v.extend(a.to_le_bytes())}}
 for t in &m.2{v.extend(t.to_le_bytes())}
 v
}
fn parse(v:&[u8])->Raw{
 let mut b=v;let n=std::array::from_fn::<_,3,_>(|_|u64::from_le_bytes(read_n(&mut b)) as usize);
 let points=(0..n[0]).map(|_|std::array::from_fn(|_|f64::from_le_bytes(read_n(&mut b)))).collect();
 let tris=(0..n[1]).map(|_|std::array::from_fn(|_|u32::from_le_bytes(read_n(&mut b)))).collect();
 let tags=(0..n[2]).map(|_|u64::from_le_bytes(read_n(&mut b))).collect();
 (points,tris,tags)
}
fn class(m:&Raw,o:&Raw)->&'static str{
 if m.1.len()!=o.1.len(){return "other"}
 let near=|a:u32,b:u32| (0..3).all(|k|(m.0[a as usize][k]-o.0[b as usize][k]).abs()<=1e-9);
 if m.1.iter().zip(&o.1).all(|(a,b)|(0..3).all(|i|near(a[i],b[i]))){return "ordered"}
 let mut by_x=std::collections::BTreeMap::<i64,Vec<usize>>::new();
 let key=|m:&Raw,t:&[u32;3]|(t.iter().map(|&i|m.0[i as usize][0]).sum::<f64>()*1e7).floor() as i64;
 for (i,t) in o.1.iter().enumerate(){by_x.entry(key(o,t)).or_default().push(i);}
 for t in &m.1{
 let k=key(m,t);
 let mut found=false;
 for (_,indices) in by_x.range_mut(k-1..=k+1){if let Some(j)=indices.iter().position(|&j|[[0,1,2],[1,2,0],[2,0,1],[0,2,1],[1,0,2],[2,1,0]].iter().any(|a|(0..3).all(|i|near(t[i],o.1[j][a[i]])))){indices.swap_remove(j);found=true;break}}
 if !found{return "other"}
 }
 "set"
}
fn sweep(){
 let f=base().join("baseline.bin");let mut writer=(mode()=="main").then(||BufWriter::new(File::create(&f).unwrap()));let mut reader=(mode()!="main").then(||BufReader::new(File::open(&f).unwrap()));
 for f in 0..14{for q in 0..7{for (s,k) in [0.01,1.,100.].into_iter().enumerate(){for (l,p) in [Plane::Xy,Plane::Xz,Plane::Yz].into_iter().enumerate(){for b in 0..16{for n in 2..=4{for lean in [0.,10.]{
 let mut c=[0.;3];if q>0{c[(q-1)/2]=if q%2==1{8192.125}else{-8192.125}}
 
 let name=format!("A-{f}-{q}-{k}-{p:?}-{b}-{n}-{lean}");
 begin(&name);let a=stock(f,n,lean,p,c,k,b);
 cap::begin(true);let e=MeshEngine::mesh_only().build(&a).err().unwrap();let raw=cap::get();let v=bytes(&raw);
 if e.message!="captured"{println!("ERROR\t{name}\t{}",e.message);}
 let result=if let Some(w)=&mut writer{w.write_all(&(v.len() as u64).to_le_bytes()).unwrap();w.write_all(&v).unwrap();"main"}
 else{let r=reader.as_mut().unwrap();let mut size=[0;8];r.read_exact(&mut size).unwrap();let mut other=vec![0;u64::from_le_bytes(size) as usize];r.read_exact(&mut other).unwrap();
 if other==v{"bits"}else{class(&raw,&parse(&other))}};
 println!("CLASS\t{name}\t{result}\t{}\t{}",raw.0.len(),raw.1.len());
 }}}}}}}
}
fn read_n<const N:usize>(b:&mut &[u8])->[u8;N]{let mut a=[0;N];b.read_exact(&mut a).unwrap();a}
fn solid_row(name:&str,s:&Solid,tag:&str){
 begin(&format!("{tag}-{name}"));
 match MeshEngine::mesh_only().build(s){Ok(m)=>record(name,tag,&m),Err(e)=>println!("ERR\t{name}\t{tag}\t{}",e.message)}
}
fn walls(name:&str,s:&Solid,at:P3,normal:P3,range:std::ops::RangeInclusive<i32>){
 for j in range{
 let t=j as f64/10.;
 let sh=Solid::Shell{solid:Box::new(s.clone()),thickness:t,open:vec![FacePick{point:at,normal}]};
 solid_row(&format!("{name}-{j}"),&sh,"wall")
 }}
fn rawbuild(n:&str,s:&Solid)->Vec<u8>{
 begin(n);cap::begin(false);
 match MeshEngine::mesh_only().build(s){Ok(m)=>{if n.starts_with("proof"){tri(&format!("{n}-preview"),&m)}record(n,"stock",&m)},Err(e)=>println!("ERR\t{n}\tstock\t{}",e.message)}
 let m=cap::get();let blob=bytes(&m);
 fs::write(base().join(format!("{}-{n}.raw",mode())),&blob).unwrap();blob
}
fn item_e(f:usize){
 std::thread::scope(|scope|{
 for t in 0..4{scope.spawn(move||{
 for a in (t..6).step_by(4){
 let lean=if a%2==0{0.}else{10.};let n=2+a/2;
 let name=format!("E-{f}-{n}-{lean}");
 let s=stock(f,n,lean,Plane::Xy,[0.;3],1.,0);
 rawbuild(&name,&s);
 walls(&name,&s,[lean,0.,25.],[0.,0.,1.],2..=31);
 }
 });}
 });
}
fn bounds(){
 for kind in ["angle","lean","width","shear"]{for x in [1e-14_f64,1e-13,1e-12,1e-11,1e-9,1e-6,1e-3]{
 let name=format!("B-{kind}-{x:e}");
 let mut v=box2(30.,30.);let mut dx=0.;
 match kind{"angle"=>v=spin(v,x.to_radians()),"lean"=>dx=x,"width"=>v=box2(30.+x,30.),_=>v[2][0]+=x}
 begin(&format!("document-{name}"));
 let file=base().join(format!("{name}.solid.unchecked"));
 if mode()=="main"{
 let mut doc=Document::new();let mut ids=vec![];
 for (pos,pts) in [([0.;3],box2(30.,30.)),([dx,0.,25.],v)]{
 let id=doc.add_sketch_placed(Plane::Xy,pos,[0.;3]).unwrap();doc.try_sketch_add(id,path(pts)).unwrap();ids.push(id);}
 doc.loft(&ids).unwrap();fs::write(&file,doc.to_json()).unwrap();}
 let reopen=||{let d=Document::from_json(&fs::read_to_string(&file).unwrap()).unwrap();d.tagged_solid_of(last(&d)).unwrap()};
 let s=reopen();display(&name,s.clone());
 let blob=rawbuild(&name,&s);let repeat=rawbuild(&format!("{name}-again"),&reopen());
 println!("REPEAT\t{name}\t{}",blob==repeat);
 walls(&name,&s,[dx,0.,25.],[0.,0.,1.],2..=31);
 }}
 let tilt=Solid::Loft{sections:vec![plane(Plane::Xy,[0.;3],path(box2(40.,20.))),plane(Plane::Xy,[0.,0.,25.],path(spin(box2(20.,20.),1e-4_f64.to_radians())))]};
 let thin=Solid::Shell{solid:Box::new(tilt),thickness:1.,open:vec![FacePick{point:[0.,0.,25.],normal:[0.,0.,1.]}]};display("tilt4",thin);
 let s=Solid::Loft{sections:[8.,11.5,15.].into_iter().enumerate().map(|(i,r)|plane(Plane::Xz,[0.,20.*i as f64,0.],Outline::Rect{center:[0.;2],size:[2.*r,r]})).collect()};
 rawbuild("about",&s);walls("about",&s,[3.,40.,2.],[0.,1.,0.],2..=31);
}
fn coarse(){
 let loft=|z,v,z2,v2|Solid::Loft{sections:vec![plane(Plane::Xy,[0.,0.,z],path(v)),plane(Plane::Xy,[0.,0.,z2],path(v2))]};
 let l=vec![[0.,0.],[40.,0.],[40.,10.],[10.,10.],[10.,30.],[0.,30.]];
 let bx=|size,z|Solid::Placed{solid:Box::new(Solid::Box{size}),position:[0.,0.,z],rotation:[0.;3]};
 let boss=Solid::Boolean{mode:solid_engine::BoolMode::Union,a:Box::new(bx([60.,40.,5.],-2.5)),tools:vec![loft(0.,box2(40.,20.),25.,box2(20.,20.))]};
 let cut=Solid::Boolean{mode:solid_engine::BoolMode::Difference,a:Box::new(bx([40.,20.,25.],12.5)),tools:vec![loft(20.,vec![[10.,20.],[30.,0.],[40.,40.]],30.,vec![[0.,20.],[20.,0.],[40.,40.]])]};
 let chamfer=|a,p|Solid::Chamfer{solid:Box::new(a),size:0.5,edges:vec![p]};
 let e1=[17.5,10.,22.5];let e2=[20.,7.5,22.5];
 let c=chamfer(cut.clone(),e1);
 for (n,s) in [("concave",chamfer(loft(0.,l.clone(),25.,l),[10.,10.,12.5])),("boss",chamfer(boss,[15.,10.,12.5])),("corner",c.clone()),("corner-round",Solid::Fillet{solid:Box::new(cut),radius:0.5,edges:vec![e1]}),("double",chamfer(c,e2))]{
 solid_row(n,&s,"preview");display(n,s);}
}
fn display(n:&str,s:Solid){
 begin(&format!("worker-{n}"));let (tx,rx)=std::sync::mpsc::channel();
 let w=DisplayWorker::new(move||{let _=tx.send(());});assert!(w.refines());
 w.submit(Job{revision:1,bodies:vec![(1,s)]});let deadline=std::time::Instant::now()+Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
 loop{while let Some((b,done))=w.poll(){if !done{continue}for (_,r) in b.bodies{match r{Ok(m)=>{if n.starts_with("proof"){tri(n,&m)}record(n,"worker",&m)},Err(e)=>println!("ERR\t{n}\tworker\t{}",e.message)}return;}}
 rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())).expect("waiting for final answer");}
}
fn tracked(){
 for (i,p) in fs::read_to_string(base().join("tracked.txt")).unwrap().lines().enumerate(){
 begin(p);let txt=fs::read_to_string(p).unwrap();
 let d=match Document::from_json(&txt){Ok(d)=>d,Err(e)=>{println!("OPENERR\t{p}\t{e:?}");continue}};
 let count=d.items().iter().filter(|a|matches!(a.kind,Kind::Loft{..})).count();
 println!("PART\t{p}\t{count}\t{}\t{}",d.items().len(),txt==d.to_json());
 if count==0{continue}
 for a in d.items().iter().filter(|a|a.is_body()){
 let n=format!("C-{i}-{}",a.id);
 let is_loft=matches!(a.kind,Kind::Loft{..});println!("ITEM\t{p}\t{n}\t{is_loft}\t{}",a.id);
 if let Some(s)=d.tagged_solid_of(a.id){if is_loft{rawbuild(&n,&s);}display(&n,s)}else{println!("NOSOLID\t{n}")}
 }
 assert_eq!(txt,fs::read_to_string(p).unwrap());
 }}
use solid_engine::{Engine,MeshEngine,Mesh,Outline,Plane,FacePick,Segment,P3,shown_step,rounded_within};
use solid_model::{Document,Kind,ItemId,CombineMode};
use std::{fs,env,path::{Path,PathBuf},sync::Arc,fmt::Write,time::Duration};
fn base()->PathBuf{env::var("REVIEW").unwrap().into()}
fn mode()->String{env::var("LABEL").unwrap()}
fn last(d:&Document)->ItemId{d.items().last().unwrap().id}
fn build(d:&Document,id:ItemId,mesh:bool)->Result<Arc<Mesh>,String>{
 let s=d.tagged_solid_of(id).or_else(||d.reference_plane_query(id)).ok_or("no recipe")?;
 if mesh {MeshEngine::mesh_only().build(&s)}else{MeshEngine::new().build_within(&s,Duration::from_secs(include!("../../../tools/gate/hang-seconds")))}.map_err(|e|e.message)
}
fn tri(n:&str,m:&Mesh){
 let mut out=String::new();
 for p in &m.positions {writeln!(out,"v {:.10} {:.10} {:.10}",p[0],p[1],p[2]).unwrap();}
 for a in m.indices.chunks(3){writeln!(out,"f {} {} {}",a[0],a[1],a[2]).unwrap();}
 fs::write(base().join(format!("{}-{n}.tri",mode())),out).unwrap()
}
fn record(n:&str,k:&str,m:&Mesh){
 let v=m.shown_volume(0.);
 println!("ROW\t{n}\t{k}\t{}\t{:.12}\t{:.12}\t{:.12}\t{:.6}\t{}\t{}\t{}\t{:?}",m.exact,m.volume,v.value,v.error,rounded_within(v.value,v.error),shown_step(v.error),m.indices.len()/3,m.face_info.len(),m.approximation_reason());
}
fn compare(n:&str,p:&Path,group:&str){
 begin(n);let raw=fs::read_to_string(p).unwrap();let d=Document::from_json(&raw).unwrap();let id=last(&d);
 if let Some(s)=d.tagged_solid_of(id).or_else(||d.reference_plane_query(id)){display(n,s)}else{println!("NOSOLID\t{n}")}
 let control=n=="A-control";
 let same=d.to_json()==raw && fs::read_to_string(p).unwrap()==raw;
 let src=match &d.item(id).unwrap().kind{Kind::Fillet{source,..}|Kind::Chamfer{source,..}=>Some(*source),_=>None};
 let dump=n.starts_with("A-")||["broken-chamfer","slope-chamfer","tilt-chamfer"].contains(&n);
 if n=="threeSq"{
 let m=build(&d,id,false).unwrap();
 println!("FACE {:?} crease={:?}",m.face_info,m.edge_at([7.,0.,20.]));
 for z in [10.,30.]{
 let f=m.face_at([if z==10.{8.5}else{6.},0.,z],[1.,0.,if z==10.{0.15}else{0.1}]);
 println!("OFFER z={z} face={f:?} name={:?} sketch={}",f.and_then(|i|m.face_name(i as usize)),f.and_then(|i|m.sketch_support(i as usize)).is_some());
 }}
 if group=="parts" && !n.contains("-fillet") && !n.contains("-chamfer"){
 if let Ok(m)=build(&d,id,true){record(n,"preview",&m);
 if n.starts_with("steep")||n.contains("45.")||n.contains("44.999")||n=="R30_0_46"||n=="poly6"||n=="R30_0_45"{tri(n,&m);}
 }}
 let mut why=String::new();let mut hist=String::new();let mut equal=false;
 let mut center=[f64::NAN;3];
 match build(&d,id,control){
 Ok(m)=>{
 record(n,"final",&m);
 if dump||n.starts_with("X-")||n.starts_with("C-"){tri(n,&m);}
 if let Some(source)=src{
 let old=build(&d,source,control).unwrap();if dump{tri(&format!("{n}-base"),&old);}
 let key=|p:&[f32;3]|p.map(|x|(x*10000.).round() as i64);
 let keys:std::collections::HashSet<_>=old.positions.iter().map(key).collect();
 let added:Vec<_>=m.positions.iter().filter(|p|!keys.contains(&key(p))).collect();
 center=std::array::from_fn(|k|added.iter().map(|p|p[k] as f64).sum::<f64>()/added.len() as f64);
 }
 if n.starts_with("C-"){println!("CRESULT {n} {:?}",m.shown_centre(0.).0);}
 },
 Err(e)=>{why=e;
 if let Some(h)=d.build_history(id,&mut MeshEngine::new(),&||false){
 if let Some(r)=h.rows.get(&id){hist=format!("{:?}",r.reason());
 if let (Some(m),Some(source))=(&r.mesh,src){
 let old=build(&d,source,false).unwrap();
 equal=old.positions==m.positions && old.indices==m.indices && old.volume==m.volume;
 }}}
 }}
 println!("STATUS\t{group}\t{n}\t{same}\t{why}\t{hist}\t{equal}\t{}\t{}\t{}\t{:?}",center[0],center[1],center[2],d.open_notes());
}
fn replay(){
 let prior=base().parent().unwrap().join("read2");
 for (group,folder) in [("docs",prior.join("docs")),("parts",prior.join("parts")),("generated",PathBuf::from(env::var("AUTHOR").unwrap()).join("r3/gen"))]{
 let mut files:Vec<_>=fs::read_dir(folder).unwrap().map(|p|p.unwrap().path()).collect();files.sort();
 for file in files{let Some(n)=file.file_name().unwrap().to_str().unwrap().trim_end_matches(".unchecked").strip_suffix(".solid") else{continue};
 if std::panic::catch_unwind(||compare(n,&file,group)).is_err(){println!("PANIC {group} {n}");}
 }}
}
fn proof(){
 for line in fs::read_to_string(base().join("proof.txt")).unwrap().lines(){
 let fields:Vec<usize>=line.split('-').skip(1).map(|a|a.parse().unwrap()).collect();
 let (f,n,lean,j)=(fields[0],fields[1],fields[2] as f64,fields[3]);
 let name=format!("proof-{line}");
 begin(&name);
 let file=base().join(format!("{name}.solid.unchecked"));
 if mode()=="main"{
 let mut d=Document::new();let mut ids=vec![];
 let Solid::Loft{sections}=stock(f,n,lean,Plane::Xy,[0.;3],1.,0) else{unreachable!()};
 for a in sections{
 let id=d.add_sketch_placed(Plane::Xy,a.frame.position,[0.;3]).unwrap();
 d.try_sketch_add(id,a.profile.outlines[0].clone()).unwrap();ids.push(id);
 }
 let l=d.loft(&ids).unwrap();
 let r=d.shell(l,j as f64/10.,Some(FacePick{normal:[0.,0.,1.],point:[lean,0.,25.]})).unwrap();
 d.set_pick_names(r,vec![None]);fs::write(&file,d.to_json()).unwrap();
 }
 let text=fs::read_to_string(&file).unwrap();
 let d=Document::from_json(&text).unwrap();
 let l=last(&d);let s=d.tagged_solid_of(l).unwrap();
 let raw=rawbuild(&name,&s);
 println!("VERIFY\t{line}\t{}\t{}\t{:?}",raw==fs::read(base().join(format!("{}-E-{f}-{n}-{lean}.raw",mode()))).unwrap(),d.to_json()==text,d.open_notes());
 display(&name,s.clone());
 if mode()=="head"{
 begin(&format!("history-{name}"));
 if let Some(h)=d.build_history(l,&mut MeshEngine::new(),&||false){if let Some(r)=h.rows.get(&l){
 println!("HIST\t{name}\t{:?}\t{:?}",r.reason(),r.mesh.as_ref().map(|m|m.volume));}}
 }
 assert_eq!(text,fs::read_to_string(&file).unwrap());
 }}
fn large(){
 for (w,h,z,degrees) in [(1700.,1700.,1700.,44_f64),(1800.,1800.,1800.,44.),(3000.,3000.,3000.,44.),(30000.,30000.,30000.,44.),(1300.,130.,700.,76.),(1200.,120.,600.,75.)]{
 let name=format!("large-{w}");begin(&name);
 let file=base().join(format!("{name}.solid.unchecked"));
 if mode()=="main"{
 let mut d=Document::new();let mut ids=vec![];
 for (height,deg) in [(0.,0.),(z,degrees)]{
 let id=d.add_sketch_placed(Plane::Xy,[0.,0.,height],[0.;3]).unwrap();d.try_sketch_add(id,path(spin(box2(w,h),deg.to_radians()))).unwrap();ids.push(id);}
 d.loft(&ids).unwrap();fs::write(&file,d.to_json()).unwrap();
 }
 let d=Document::from_json(&fs::read_to_string(file).unwrap()).unwrap();
 let s=d.tagged_solid_of(last(&d)).unwrap();rawbuild(&name,&s);display(&name,s);
 }
}

fn cavity(f:usize){
 for n in (if mode()=="main"&&env::var("LONG").is_ok(){3}else{2})..=(if mode()=="main"&&env::var("LONG").is_err(){2}else{4}){for lean in [0.,10.]{
 let name=format!("E-{f}-{n}-{lean}");
 let s=stock(f,n,lean,Plane::Xy,[0.;3],1.,0);
 for j in 2..=31{
 let t=j as f64/10.;
 let sh=Solid::Shell{solid:Box::new(s.clone()),thickness:t,open:vec![FacePick{point:[lean,0.,25.],normal:[0.,0.,1.]}]};
 display(&format!("{name}-{j}"),sh);
 } }}
}
fn bclass(){
 for kind in ["angle","lean","width","shear"]{for x in [1e-14_f64,1e-13,1e-12,1e-11,1e-9,1e-6,1e-3]{
 let n=format!("B-{kind}-{x:e}");begin(&n);
 let load=|tag:&str|fs::read(base().join(format!("{tag}-{n}.raw"))).unwrap();
 let (a,b)=(load("main"),load("head"));
 println!("LIMIT\t{n}\t{}",if a==b{"bits"}else{class(&parse(&a),&parse(&b))});
 }}
}

fn main(){
 let arg=env::args().nth(1).unwrap();
 match arg.as_str(){"A"=>sweep(),"tight"=>{tightbounds();if mode()=="head"{tightbclass()}},"E2"=>cavity(2),"E7"=>cavity(7),"limits"=>bclass(),"proof"=>proof(),"large"=>large(),"B"=>bounds(),"C"=>tracked(),"D"=>replay(),"five"=>coarse(),_=>item_e(arg.parse().unwrap())}
}

fn tightbounds(){
 for kind in ["width"]{for x in [4e-10_f64,4.9e-10,6e-10,8e-10]{
 let name=format!("B-{kind}-{x:e}");
 let mut v=box2(30.,30.);let mut dx=0.;
 match kind{"angle"=>v=spin(v,x.to_radians()),"lean"=>dx=x,"width"=>v=box2(30.+x,30.),_=>v[2][0]+=x}
 begin(&format!("document-{name}"));
 let file=base().join(format!("{name}.solid.unchecked"));
 if mode()=="main"{
 let mut doc=Document::new();let mut ids=vec![];
 for (pos,pts) in [([0.;3],box2(30.,30.)),([dx,0.,25.],v)]{
 let id=doc.add_sketch_placed(Plane::Xy,pos,[0.;3]).unwrap();doc.try_sketch_add(id,path(pts)).unwrap();ids.push(id);}
 doc.loft(&ids).unwrap();fs::write(&file,doc.to_json()).unwrap();}
 let reopen=||{let d=Document::from_json(&fs::read_to_string(&file).unwrap()).unwrap();d.tagged_solid_of(last(&d)).unwrap()};
 let s=reopen();display(&name,s.clone());
 let blob=rawbuild(&name,&s);let repeat=rawbuild(&format!("{name}-again"),&reopen());
 println!("REPEAT\t{name}\t{}",blob==repeat);
 walls(&name,&s,[dx,0.,25.],[0.,0.,1.],2..=31);
 }}
}


fn tightbclass(){
 for kind in ["width"]{for x in [4e-10_f64,4.9e-10,6e-10,8e-10]{
 let n=format!("B-{kind}-{x:e}");begin(&n);
 let load=|tag:&str|fs::read(base().join(format!("{tag}-{n}.raw"))).unwrap();
 let (a,b)=(load("main"),load("head"));
 println!("LIMIT\t{n}\t{}",if a==b{"bits"}else{class(&parse(&a),&parse(&b))});
 }}
}

