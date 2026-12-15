use solid_engine::{Engine,MeshEngine,DisplayWorker,Job,Plane,SketchFrame,Outline,Segment,P3,P2,Solid,Mesh,plane_axes};
use solid_model::{Document,Kind,ItemId,PlaneFace,PlaneSupport,ReferencePlane,ShapeKind};
use std::{env,fs,f64::consts::PI,sync::mpsc,time::{Duration,Instant}};
fn dot(a:P3,b:P3)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn sub(a:P3,b:P3)->P3{std::array::from_fn(|i|a[i]-b[i])}
fn axis(p:Plane)->&'static str{match p{Plane::Xy=>"Front",Plane::Xz=>"Top",Plane::Yz=>"Right"}}
fn section(d:&mut Document,e:&mut MeshEngine,p:Plane,route:&str,k:usize)->(ItemId,SketchFrame){
 let n=plane_axes(p).2;
 let h=[40.,80.][k];
 let id=match route{
 "base"|"moved"|"turn"|"shift"=>{
  let id=d.add_sketch(p);
  if route!="base" {let u=plane_axes(p).0; d.set_position(id,std::array::from_fn(|i|h*n[i]+if route=="shift"{u[i]*[9.,17.][k]}else{0.}));}
  if route=="turn"{d.set_rotation(id,n.map(|x|x*90.));} id
 },
 "zero"|"+"|"-"=>{let pl=d.add_reference_plane(ReferencePlane{support:PlaneSupport::Base(p),offset:if route=="zero"{0.}else if route=="+"{h}else{-h}},vec![]).unwrap();d.add_sketch_on_plane(pl).unwrap()},
 _=>{
  let b=d.add(ShapeKind::Box);
  let m=e.build(&d.tagged_solid_of(b).unwrap()).unwrap();
  let faces:Vec<_>=(0..m.face_info.len()).filter_map(|i|m.sketch_support(i)).collect();assert_eq!(faces.len(),6);
  let get=|s:f64| faces.iter().find(|(_,g,_)|dot(g.normal,n)*s>0.99).unwrap().clone();
  let s=if route.ends_with('+'){1.}else{-1.};
  let (name,grid,plane)=get(s);
  let support=PlaneFace{target:b,grid,plane};
  let offset=if route.starts_with("out"){5.}else if route.starts_with("in"){-5.}else{0.};
  let mid=route.starts_with("mid");
  let dist=if mid{0.}else{dot(grid.origin,n)+s*offset};
  d.set_position(b,n.map(|x|(h-dist)*x));d.set_visible(b,false);
  if route.starts_with("direct"){
   let f=m.resolve_sketch_plane(&name,&grid,plane).unwrap();
   let id=d.add_sketch(plane);d.attach_sketch(id,b,name,grid,plane,(f.position,f.rotation)).unwrap();id
  }else{
   let (support,names)=if mid{let(other,g,q)=get(-s);(PlaneSupport::Midway([support,PlaneFace{target:b,grid:g,plane:q}]),vec![name,other])}else{(PlaneSupport::Face(support),vec![name])};
   let pl=d.add_reference_plane(ReferencePlane{support,offset},names).unwrap();
   d.set_visible(pl,false);d.add_sketch_on_plane(pl).unwrap()
  }
 }};
 let f=if let Some(q)=d.sketch_plane_query(id){e.build(&q).unwrap().sketch_frame.unwrap()}else{d.section(id).unwrap().frame};
 let expected=match route{"base"|"zero"=>0.,"-"=>-h,_=>h};
 assert!((dot(f.position,n)-expected).abs()<1e-7,"{route} {p:?} {f:?} {expected}");
 (id,f)
}
fn draw(d:&mut Document,id:ItemId,f:SketchFrame,p:Plane,shape:&str,r:f64,c:P2){
 let (u,v,_)=plane_axes(p);let (a,b,_)=f.axes();
 let pt=|x:f64,y:f64|{let w=std::array::from_fn(|i|(c[0]+r*x)*u[i]+(c[1]+r*y)*v[i]-f.position[i]);[a,b].map(|t|(dot(t,w)*1e8).round()/1e8)};
 match shape{
 "circle"=>{d.try_sketch_add(id,Outline::Circle{center:pt(0.,0.),radius:r}).unwrap();},
 "rect"=>{let wh=sub2(pt(1.,0.5),pt(-1.,-0.5));d.try_sketch_add(id,Outline::Rect{center:pt(0.,0.),size:wh.map(f64::abs)}).unwrap();},
 "slot"=>{d.sketch_slot(id,pt(-0.5,0.),pt(0.5,0.),r).unwrap();},
 _=>{let start=pt(-1.,-1.);d.sketch_add_path(id,start,&[Segment::Line{to:pt(0.,-1.)},Segment::Arc{through:pt(1.,0.),to:pt(0.,1.)},Segment::Line{to:pt(-1.,1.)},Segment::Line{to:start}],&[]).unwrap();}
 }
}
fn sub2(a:P2,b:P2)->P2{[a[0]-b[0],a[1]-b[1]]}
struct Row{tag:String,shape:&'static str,p:Plane,h1:f64,h2:f64,r:f64,off:bool,miss:f64}
fn fmt(v:f64)->String{let t=format!("{v:.3}");let s=t.trim_end_matches('0').trim_end_matches('.');if s=="-0"{"0".into()}else{s.into()}}
fn measured(m:&Mesh,row:&Row)->String{
 let vol=m.shown_volume(row.miss); let area=m.shown_area(row.miss); let (c,err)=m.shown_centre(row.miss);
 let [x,y,z]=c.map(|v|fmt(solid_engine::rounded_within(v,err)));
 let [lo,hi]=m.exact_bounds.unwrap_or_else(||[m.min,m.max].map(|v|v.map(f64::from)));
 let [a,b,d]=sub(hi,lo).map(fmt);
 let (prefix,suffix,word)=if m.exact{("","","volume ")}else{("about "," (approximate)","about ")};
 let sv=fmt(vol.shown());let ar=fmt(area.shown());let mass=fmt(solid_engine::rounded_within(vol.value/1000.,vol.error/1000.));
 let (u,v,n)=plane_axes(row.p);
 let mut maxdev=0f64;let mut midpoints=0;
 for tri in m.indices.chunks_exact(3){
  for j in 0..3{
   let a=m.positions[tri[j] as usize].map(f64::from);let b=m.positions[tri[(j+1)%3] as usize].map(f64::from);
   let ha=dot(n,a);let hb=dot(n,b);let hm=(row.h1+row.h2)/2.;
   if (ha-hm)*(hb-hm)>0.||ha==hb{continue;}
   let q:P3=std::array::from_fn(|i|a[i]+(b[i]-a[i])*(hm-ha)/(hb-ha));
   let (cx,cy)=if row.off{(5.,1.5)}else{(2.,3.)};let x=dot(u,q)-cx;let y=dot(v,q)-cy;let r=(row.r+8.)/2.;
   let dev=match row.shape{"circle"=>x.hypot(y)-r,"rect"=>(x.abs()-r).max(y.abs()-r/2.),"slot"=>(x.abs()-r/2.).max(0.).hypot(y)-r/2.,_ if x>0.=>x.hypot(y)-r,_=>(-x-r).max(y.abs()-r)};
   maxdev=maxdev.max(dev.abs());midpoints+=1;
  }
 }
 format!("{}\t{}\t{:.10}\t{}\t{}\t{prefix}{a} x {b} x {d} mm, {word}{sv} mm3\t{prefix}{ar} mm2, centre ({x}, {y}, {z}){suffix}\tMass {prefix}{mass} g\t{midpoints}\t{maxdev:.8}\t{}\t{}",if m.exact{"exact"}else{"approx"},m.approximation_reason().unwrap_or(""),m.volume,sv,vol.error,m.face_names.iter().flatten().count(),m.edge_names.iter().flatten().count())
}
fn main(){
 let root=env::var("MEASURE_DIR").unwrap();let wait=Duration::from_secs(fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
 let (tx,rx)=mpsc::channel();let w=DisplayWorker::new(move||{let _=tx.send(());});assert!(w.refines());
 let mut e=MeshEngine::new();let mut rows=Vec::new();let mut jobs=vec![];let mut rev=0;
 let mut run=|rows:&mut Vec<Row>,jobs:&mut Vec<(u64,Solid)>|{
  rev+=1;let mut left=jobs.len();if left==0{return;}
  w.submit(Job{revision:rev,bodies:std::mem::take(jobs)});
  let mut deadline=Instant::now()+wait;
  while left>0{
   while let Some((built,done))=w.poll(){if !done{continue;}assert_eq!(built.revision,rev);
    for (idx,res) in built.bodies{let row=&rows[idx as usize];let answer=match res{Ok(m)=>measured(&m,row),Err(err)=>format!("refused\t{}",err.message)};
     println!("{}\t{answer}",row.tag);left-=1;deadline=Instant::now()+wait;
    }
   }
   if left>0{rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("waiting for display final");}
  }
  assert!(w.take_failure().is_none());rows.clear();eprintln!("batch {rev} complete");
 };
 println!("axis1\troute1\taxis2\troute2\tshape\tr2\toff\th1\th2\tf1\tf2\tgeometry\torder\thand\tstate\treason\traw\tshown\terror\tmeasure\tarea\tmass\tmidpoints\tmid_error\tnamed_faces\tnamed_edges");
 let routes=["zero","moved","base","+","-","face+","face-","direct+","direct-","mid+","mid-","out+","out-","in+","in-","turn","shift"];
 let planes=[Plane::Xy,Plane::Xz,Plane::Yz];
 for p in planes{for q in planes{for a in routes{for b in routes{
 if p!=q || !(matches!(a,"zero"|"moved")||matches!(b,"zero"|"moved")){continue;}
 if p!=q && !matches!((a,b),("base","+")|("direct-","mid+")|("face+","direct+")){continue;}
 for shape in ["circle","rect","slot","arc"]{for r in [8.,15.]{for off in [false,true]{
 let mut d=Document::new();let (i,f)=section(&mut d,&mut e,p,a,0);let (j,g)=section(&mut d,&mut e,q,b,1);
 draw(&mut d,i,f,p,shape,8.,[2.,3.]);draw(&mut d,j,g,q,shape,r,if off{[8.,0.]}else{[2.,3.]});
 let (kind,candidate)=d.loft_candidate(&[i,j],|id|Some(if id==i{f}else{g})).unwrap();
 let Kind::Loft{ref sections}=kind else{unreachable!()};let order=if sections[0]==i{"1,2"}else{"2,1"};
 let h1=dot(f.position,plane_axes(p).2);let h2=dot(g.position,plane_axes(q).2);
 let geom=if p!=q{"tilt"}else if (h2-h1).abs()<1e-8{"same"}else if dot(f.axes().2,g.axes().2)<0.{"flip"}else if dot(f.axes().0,g.axes().0)<0.99999{"turn"}else{"aligned"};
 let hand=if matches!(geom,"tilt"|"same"){String::new()}else{format!("{:.10}",(h2-h1).abs()*(64.+8.*r+r*r)/3.*match shape{"circle"=>PI,"rect"=>2.,"slot"=>1.+PI/4.,_=>2.+PI/2.})};
 let tag=format!("{}\t{a}\t{}\t{b}\t{shape}\t{r}\t{off}\t{h1}\t{h2}\t{f:?}\t{g:?}\t{geom}\t{order}\t{hand}",axis(p),axis(q));
 let (solid,miss)=if matches!(geom,"tilt"|"same"){(candidate,0.)}else{
 let id=d.commit_built_section(d.revision(),&kind).unwrap();
 if p==Plane::Xy&&p==q&&a=="base"&&matches!(b,"+"|"face-"|"turn"|"shift")&&r==15.{
 fs::write(format!("{root}/parts/{shape}-{b}-{off}.solid"),d.to_json()).unwrap();}
 (d.tagged_solid_of(id).unwrap(),d.sketch_miss(id))};
 jobs.push((rows.len() as u64,solid));rows.push(Row{tag,shape,p,h1,h2,r,off,miss});
 if jobs.len()>=160{run(&mut rows,&mut jobs);if env::var("FIRST").is_ok(){return;}}
 }}}
 }}}}
 run(&mut rows,&mut jobs);
}
