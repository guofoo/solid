fn height(m:&Mesh,x:f64,y:f64)->f64{
 let mut z:f64=-1000.;
 for (_, [a,b,c]) in m.face_triangles(){
 let det=(b[0]-a[0])*(c[1]-a[1])-(c[0]-a[0])*(b[1]-a[1]);
 if det.abs()<1e-12 {continue}
 let u=((x-a[0])*(c[1]-a[1])-(y-a[1])*(c[0]-a[0]))/det;
 let v=((b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]))/det;
 if u>=-1e-9 && v>=-1e-9 && u+v<=1.+1e-9 {z=z.max(a[2]+u*(b[2]-a[2])+v*(c[2]-a[2]))}
 }
 z
}
fn tracked(e:&mut E){
 let mut d=load("crates/model/tests/fixtures/pattern-checkpoint.solid");
 let old=d.to_json();file(&d,"tracked-original");
 for (i,b) in [true,false].into_iter().enumerate(){
 let id=3;
 println!("TRACK initial {:?}",d.item(id).unwrap().kind.whole_body());
 println!("edit {}",d.set_whole_body(id,b));
 d=save_open(&d,&format!("tracked-{i}"));
 let h=d.build_history(id,e,&||false).unwrap();
 for (id,row) in &h.rows {println!("TRACK {i} {id} {:?} {:?}",row.reason(),row.mesh.as_ref().map(|m|m.volume));}
 }
 println!("track back {}",old==d.to_json());
}
fn save_open(d:&Document,n:&str)->Document{
 file(d,n);
 let a=load(&format!("{}/{}.solid.unchecked",env::var("OUT").unwrap(),n));
 assert_eq!(a.to_json(),d.to_json());a
}
fn create(d:&mut Document,b:Id,which:&str,whole:bool,keep:bool)->Id{
 match which{
 "mirror"=>d.wrap_body(b,|d|d.mirror_with_mode(b,Plane3::Yz,65.,keep,whole)),
 "circle"=>insert(d,b,K::Circular{axis:Axis::Z,center:[58.,0.,0.],angle:180.,count:2},whole),
 "grid"=>insert(d,b,K::LinearGrid{axis:Some(Axis::X),spacing:116.,count:2,second:PatternDirection{axis:Axis::Y,spacing:111.,count:2}},whole),
 _=>insert(d,b,linear(116.,2),whole)
 }.unwrap()
}
fn back(d:&mut Document,before:&str,label:&str){
 let after=d.to_json();assert!(d.undo());
 assert!(d.to_json()==before,"UNDO {label}");assert!(d.redo());assert!(d.to_json()==after,"REDO {label}");
}
fn picks(d:&Document)->String{format!("{:?}",d.items().iter().map(|i|&i.pick_names).collect::<Vec<_>>())}
fn law(e:&mut E){
 let (orig,b)=stock(e,-23.,-14.,12.,8.,8.);
 let m=mesh(&orig,b,e);
 for which in ["linear","mirror","circle","grid"]{
 let count=if which=="grid"{4.}else{2.};
 for site in ["left","front","plate","junction","copy","copyplate"]{
 let x=match which{"circle"=>139.,"mirror"=>153.,_=>93.};
 let y=if which=="circle"{14.}else{-14.};
 let (p,q,len)=match site{
 "left"=>([-23.,-14.,18.],[-29.,-14.,18.],8.),
 "front"=>([-23.,-14.,18.],[-23.,-18.,18.],12.),
 "plate"=>([36.,32.,10.],[-50.,0.,10.],100.),
 "copy"=>([x,y,18.],[x+6.,y,18.],8.),
 "copyplate"=>{let xc=if which=="mirror"{130.}else{116.};([xc,32.,10.],[xc+50.,0.,10.],100.)},
 _=>([36.,32.,10.],[-29.,-14.,10.],-8.)};
 for k in ["Chamfer","Fillet","HoleFace","SketchFaceExtrude","UpToFace","Project"]{
 if matches!(site,"front"|"junction") && !matches!(k,"Chamfer"|"Fillet"){continue}
 for start in [false,true]{
 for timing in ["earlier","later"]{
 if site.starts_with("copy") && timing=="earlier" || site=="copyplate" && !start || site=="junction" && !start && timing=="later"{continue}
 let label=format!("{timing}/{which}/{site}/{k}/{start}");
 let mut d=Document::from_json(&orig.to_json()).unwrap();
 let (r,w,fresh)=if timing=="earlier"{
 let r=later(&mut d,b,&m,k,p,q);
 let mut alt=Document::from_json(&d.to_json()).unwrap();
 create(&mut alt,b,which,!start,true);
 let w=create(&mut d,b,which,start,true);
 (r,w,Some(alt.to_json()))
 }else{
 let w=create(&mut d,b,which,start,true);
 let mw=mesh(&d,w,e);
 (later(&mut d,w,&mw,k,p,q),w,None)
 };
 let initial=d.to_json();let names=picks(&d);
 let cut=|whole:bool|delta(k,len,if site=="copy" && !whole {8.}else{p[2]});let expected=|whole| (if whole {count*100768.}else{100000.+count*768.})+cut(whole);
 check(&format!("{label}/start"),&d,r,e,k,p,q,expected(start));
 for step in 1..=2{
 let dest=if step==1{!start}else{start};let before=d.to_json();
 assert!(d.set_whole_body(w,dest));back(&mut d,&before,&label);
 if site.starts_with("copy"){assert!(names==picks(&d),"changed copy {label}")}
 if step==1{if let Some(ref fresh)=fresh{if d.to_json()!=*fresh{println!("DIFF {label}")}}}
 else if d.to_json()!=initial{println!("RETURN {label}")}
 let mut opened=save_open(&d,&format!("step-{step}-{}",label.replace('/',"-")));
 check(&format!("{label}/{step}"),&opened,r,e,k,p,q,expected(dest));
 opened.delete_unasked(&[w],&Default::default()).unwrap();
 check(&format!("{label}/remove{step}"),&opened,r,e,k,p,q,100768.+delta(k,len,p[2]));
 }
 if which=="mirror" && !site.starts_with("copy") && timing=="earlier"{
 let mut off=Document::from_json(&orig.to_json()).unwrap();
 let r0=later(&mut off,b,&m,k,p,q);
 let w0=create(&mut off,b,which,start,false);
 if k=="Chamfer" && site=="left"{file(&off,&format!("legacy-{start}"));}
 assert!(d.set_mirror(w,Plane3::Yz,65.,false));
 assert!(d.to_json()==off.to_json() && picks(&d)==names,"off {label}");
 back(&mut d,&initial,&label);
 check(&format!("keep/{label}/absent"),&off,r0,e,k,p,q,100768.+cut(start));
 assert!(off.set_mirror(w0,Plane3::Yz,65.,true));
 assert!(off.to_json()==initial);
 check(&format!("keep/{label}/restored"),&off,r0,e,k,p,q,expected(start));
 }
 if which=="mirror" && site.starts_with("copy"){
 let mut off=Document::from_json(&orig.to_json()).unwrap();
 let w0=create(&mut off,b,which,start,false);
 let mm=mesh(&off,w0,e);
 let r0=later(&mut off,w0,&mm,k,p,q);
 let ns=picks(&off);
 check(&format!("only/{label}/absent"),&off,r0,e,k,p,q,100768.+cut(start));
 assert!(off.set_mirror(w0,Plane3::Yz,65.,true));assert!(ns==picks(&off));
 check(&format!("only/{label}/restored"),&off,r0,e,k,p,q,expected(start));
 }
 println!("DONE {label}");
 }
 }
 }
 }
 }
}
fn interrupted(e:&mut E){
 let (orig,b)=stock(e,-23.,-14.,12.,8.,8.);
 for which in ["linear","mirror"]{
 for start in [true,false]{
 for site in ["left","plate","junction"]{
 for k in ["Chamfer","HoleFace","Project"]{
 if site=="junction" && (k!="Chamfer" || !start){continue}
 let (p,q,len)=match site{
 "left"=>([-23.,-14.,18.],[-29.,-14.,18.],8.),
 "plate"=>([36.,32.,10.],[-50.,0.,10.],100.),
 _=>([36.,32.,10.],[-29.,-14.,10.],-8.)};
 let mut d=Document::from_json(&orig.to_json()).unwrap();
 let w=create(&mut d,b,which,start,true);
 let mw=mesh(&d,w,e);
 let r=later(&mut d,w,&mw,k,p,q);
 let tag=format!("interrupt/{which}/{site}/{k}/{start}");
 let old=picks(&d);
 let expected=|whole| (if whole {201536.}else{101536.})+delta(k,len,p[2]);
 check(&format!("{tag}/before"),&d,r,e,k,p,q,expected(start));
 d.set_suppressed(b,true);
 let applied=d.set_whole_body(w,!start);
 d.set_suppressed(b,false);
 println!("REACH {tag} {applied} {} {} {:?}",old==picks(&d),d.item(w).unwrap().kind.whole_body().unwrap(),d.item(r).unwrap().pick_names);
 check(&format!("{tag}/resumed"),&d,r,e,k,p,q,expected(!start));
 if site=="left" && k=="Chamfer"{file(&d,&format!("interrupted-{which}-{start}"));}
 }
 }
 }
 }
}
fn pause(e:&mut E) {
 let (orig,b)=stock(e,-23.,-14.,12.,8.,8.);
 for which in ["line23","mirror0","circle","grid","mirror","linear"]{
 let mut base=Document::from_json(&orig.to_json()).unwrap();
 let w=match which{"line23"=>insert(&mut base,b,linear(23.,3),false).unwrap(),"mirror0"=>base.wrap_body(b,|d|d.mirror_with_mode(b,Plane3::Yz,0.,true,false)).unwrap(),_=>create(&mut base,b,which,false,true)};
 let mm=mesh(&base,w,e);
 for site in ["left","plate","junction","copy"]{
 let (x,y)=match which{"line23"=>(0.,-14.),"mirror0"=>(23.,-14.),"mirror"=>(153.,-14.),"circle"=>(139.,14.),_=>(93.,-14.)};
 let (p,q,len)=match site{
 "left"=>([-23.,-14.,18.],[-29.,-14.,18.],8.),
 "plate"=>([36.,32.,10.],[-50.,0.,10.],100.),
 "copy"=>([x,y,18.],[x+6.,y,18.],8.),
 _=>([36.,32.,10.],[-29.,-14.,10.],-8.)};
 for k in ["Chamfer","Fillet","HoleFace","SketchFaceExtrude","UpToFace","Project"]{
 if site=="junction" && !matches!(k,"Chamfer"|"Fillet") || site=="copy" && !matches!(k,"Chamfer"|"Fillet"){continue}
 let mut d=Document::from_json(&base.to_json()).unwrap();
 let r=later(&mut d,w,&mm,k,p,q);
 let tag=format!("pause/{which}/{site}/{k}");
 let old=d.to_json();
 let expected=100000.+768.*match which{"grid"=>4.,"line23"=>3.,_=>2.}+delta(k,len,p[2]);
 check(&format!("{tag}/before"),&d,r,e,k,p,q,expected);
 if site=="left" && k=="Chamfer"{file(&d,&format!("pause-pre-{which}"));}
 assert!(d.set_suppressed(b,true));
 for value in [true,false]{let was=d.to_json();assert!(d.set_whole_body(w,value));back(&mut d,&was,&tag);}
 assert!(d.set_suppressed(b,false));
 println!("RESUME {tag} {}",old==d.to_json());
 check(&format!("{tag}/after"),&d,r,e,k,p,q,expected);
 if site=="left" && k=="Chamfer"{file(&d,&format!("pause-post-{which}"));}
 }
 }
 }
}
fn seedhole(e:&mut E){
 let mut d=Document::new();let s=d.add_sketch(Plane::Xy);d.try_sketch_add(s,Outline::Rect{center:[0.,0.],size:[100.,100.]}).unwrap();let t=d.extrude(s,10.).unwrap();
 let m=mesh(&d,t,e);
 let at=FacePick{point:[-44.,-14.,10.],normal:Z};
 let n=m.face_name(m.face_at(at.point,Z).unwrap() as usize).unwrap().clone();
 let (at,n)=m.anchored_hole_entry(&n,at).unwrap_or((at,n));
 let b=d.hole(t,10.,Some(4.),at).unwrap();d.set_pick_names(b,vec![Some(n)]);
 let w=insert(&mut d,b,linear(88.,2),true).unwrap();
 let mm=mesh(&d,w,e);let p=[-44.,-14.,6.];
 let r=later(&mut d,w,&mm,"HoleFace",p,p);
 file(&d,"seedhole");
 check("seedhole-before",&d,r,e,"HoleFace",p,p,188000.-109.*PI);
 assert!(d.set_suppressed(b,true));assert!(d.set_whole_body(w,false));assert!(d.set_suppressed(b,false));
 file(&d,"seedhole-after");
 check("seedhole-after",&d,r,e,"HoleFace",p,p,100000.-209.*PI);
}
fn sidecheck(e:&mut E){
 for name in ["side-ready-before","side-ready","piece-70"]{
 let d=load(&format!("../{name}.solid.unchecked"));
 let m=mesh(&d,13,e);let mut floor=[0.;3];
 for (j,y) in [28.3,30.1,31.7].into_iter().enumerate(){
 for (_,tri) in m.face_triangles(){
 let [a,b,c]=tri.map(|v|[v[1],v[2],v[0]]);
 let z=5.09;
 let det=(b[0]-a[0])*(c[1]-a[1])-(c[0]-a[0])*(b[1]-a[1]);
 if det.abs()<1e-12{continue;}
 let u=((y-a[0])*(c[1]-a[1])-(z-a[1])*(c[0]-a[0]))/det;
 let v=((b[0]-a[0])*(z-a[1])-(b[1]-a[1])*(y-a[0]))/det;
 if u>=-1e-9 && v>=-1e-9 && u+v<=1.+1e-9{floor[j]=f64::max(floor[j],a[2]+u*(b[2]-a[2])+v*(c[2]-a[2]));}
 }
 }
 println!("SIDE {name} {:.7} {floor:?}",m.volume);
 }
}
fn knobs(){
 for path in include_str!("files2").lines().filter(|a|a.starts_with("docs/") && ["knob-probe.solid","knob-v1.solid","knob-n2.solid"].iter().any(|f|a.ends_with(f))){
 let d=load(path);
 let h=d.build_history(13,&mut E::new(),&||false).unwrap();
 for id in [10,13] {
 let row=&h.rows[&id];let m=row.mesh.as_ref().unwrap();
 let exact=mesh(&d,id,&mut E::new());
 println!("RECHECK {path} {id} {:?} {} {:.8} {} {:.8}",row.reason(),m.exact,m.volume,exact.exact,exact.volume);
 }
 }
}
