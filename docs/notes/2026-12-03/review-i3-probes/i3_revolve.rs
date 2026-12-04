#[path="support/temp_place.rs"] mod temp_place;
use solid_engine::{MeshEngine,Outline,Plane,FacePick,Segment,StepFile,import_step,Plane3};
use solid_model::{Document,RevolveAxis,LooseCurve,SketchPoint,PatternKind,Axis};
use std::{f64::consts::PI,path::PathBuf,time::Duration};
fn limit()->Duration{Duration::from_secs(include!("../../../tools/gate/hang-seconds"))}
fn section(d:&mut Document,x:[f64;2],r:[f64;2],zero:f64)->u64{let s=d.add_sketch(Plane::Xy);
 d.try_sketch_add(s,Outline::Rect{center:[(x[1]+x[0])/2.,zero+(r[0]+r[1])/2.],size:[x[1]-x[0],r[1]-r[0]]}).unwrap();s}
fn axis(d:&mut Document,s:u64,zero:f64)->RevolveAxis{if zero==0.{return RevolveAxis::Horizontal}
 let l=d.sketch_add_curve(s,LooseCurve::Line{a:SketchPoint::At([-22.,zero]),b:SketchPoint::At([22.,zero])}).unwrap();RevolveAxis::Line(l)}
fn setup(bore:f64,offset:f64)->(Document,u64){let mut d=Document::new();let s=section(&mut d,[-20.,20.],[bore,12.],offset);let a=axis(&mut d,s,offset);let b=d.revolve_on(s,a,360.).unwrap();(d,b)}
fn perform(d:&mut Document,s:u64,a:RevolveAxis,angle:f64,e:&mut MeshEngine)->Result<(u64,u64),String>{
 let c=d.draft_automatic_cut(s,None)?.with_turn(a,angle)?.build(e,&||false).map_err(|e|e.message)?;d.commit_extrusion(c)}
fn vol(d:&Document,id:u64)->f64{let m=MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),limit()).unwrap();println!("BODY id={id} exact={} v={} bound={:?}",m.exact,m.volume,m.volume_error());m.volume}
fn check(v:f64,h:f64){assert!((v-h).abs()<0.002,"{v} vs {h}");}
fn files(d:&mut Document,key:&str,id:u64,truth:f64){
 let temp=temp_place::TempPlace::new("turn-step");let f=temp.join("groove.solid");d.save(&f).unwrap();let bytes=std::fs::read(&f).unwrap();let mut other=Document::open(&f).unwrap();other.save(&f).unwrap();assert_eq!(std::fs::read(&f).unwrap(),bytes);
 let p=PathBuf::from(std::env::var_os("I3_FIXTURES").unwrap());std::fs::copy(f,p.join(format!("turn-{key}.solid"))).unwrap();
 let mut out=StepFile::default();let s=d.tagged_solid_of(id).unwrap();
 let result=out.add("groove",&s,[0.;3],[0.;3]);if let Ok((v,_))=result{let text=String::from_utf8(out.finish().unwrap()).unwrap();let input=import_step(&text);match input{Ok(i)=>{let vs:Vec<_>=i.bodies.iter().map(|(_,b)|b.volume()).collect();println!("STEP {key} write={v} read={vs:?} hand={truth}");}Err(e)=>println!("STEP {key} error={e:?}")}}else{println!("STEP {key} write={result:?}");}
}
#[test]fn turns(){for (key,bore,zero,x,r,deg,should_remove) in [
 ("shaft",0.,0.,[4.,8.],[9.,14.],360.,true),("bore",4.,0.,[-3.,2.],[2.,7.],360.,true),
 ("end",0.,0.,[16.,24.],[0.,14.],360.,true),("quarter",3.,0.,[-1.,3.],[8.,14.],90.,true),
 ("shift",0.,26.,[-7.,2.],[10.,13.],360.,true),("touch",0.,0.,[-9.,-5.],[0.,3.],360.,true),
 ("split",0.,0.,[1.,3.],[0.,13.],360.,true),("whole",0.,0.,[-25.,25.],[0.,14.],360.,true),
 ("outside",0.,0.,[-4.,4.],[13.,14.],360.,false),("cross",0.,0.,[-1.,1.],[-2.,3.],360.,false)]{
 let (mut d,b)=setup(bore,zero);let start=vol(&d,b);let s=section(&mut d,x,r,zero);let a=axis(&mut d,s,zero);let before=d.to_json();let made=perform(&mut d,s,a,deg,&mut MeshEngine::new());
 match made{Err(e)=>{println!("REFUSAL {key} {e} unchanged={}",before==d.to_json());continue},Ok((id,t))=>{
 let real=vol(&d,id);let len=x[1].min(20.)-x[0].max(-20.);let lo=r[0].max(bore);let hi=r[1].min(12.);
 let removed=PI*(hi*hi-lo*lo)*len*deg/360.;let want=PI*(144.-bore*bore)*40.-removed;
 let centroid=2.*PI*(lo+hi)*0.5*(hi-lo)*len*deg/360.;assert!((centroid-removed).abs()<1e-9);
 println!("V {key} stock={start} created={id},{t} roots={:?} before={start} after={real} expected={want} removed_pappus={centroid}",d.roots().iter().map(|r|&r.name).collect::<Vec<_>>());assert!(should_remove);check(real,want);
 files(&mut d,key,id,want);let after=d.to_json();assert!(d.undo());assert_eq!(d.items(),Document::from_json(&before).unwrap().items());assert!(d.redo());assert_eq!(d.to_json(),after);
 if key=="shaft" {let p=[4.,10.,0.];let m=MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),limit()).unwrap();println!("wall face={:?}",m.face_at(p,[1.,0.,0.]));let h=d.hole(id,0.6,Some(2.),FacePick{point:p,normal:[1.,0.,0.]}).unwrap();check(vol(&d,h),want-2.*PI*0.09);}
 if key=="quarter"{let pat=d.pattern(id,PatternKind::Circular{axis:Axis::X,center:[0.;3],angle:180.,count:2}).unwrap();println!("CPAT {} expected {}",vol(&d,pat),want-removed);}
 if key=="shift"{let mir=d.mirror_with_mode(id,Plane3::Yz,8.,true,false).unwrap();println!("MIR {} fitting stock ends ±20",vol(&d,mir));}
 }}}
 let(mut d,_)=setup(0.,0.);let s=d.add_sketch(Plane::Xy);d.sketch_add_path(s,[0.,9.],&[Segment::Line{to:[3.,12.]}],&[]).unwrap();let before=d.to_json();println!("OPEN {:?} unchanged={}",perform(&mut d,s,RevolveAxis::Horizontal,360.,&mut MeshEngine::new()),before==d.to_json());
}
#[test]fn edit_again_before_reopen(){for op in ["point","circle","line","dimension"]{for fresh in [false,true]{
 let(mut d,_)=setup(0.,0.);let sketch=section(&mut d,[4.,8.],[9.,14.],0.);let (cut,_)=perform(&mut d,sketch,RevolveAxis::Horizontal,360.,&mut MeshEngine::new()).unwrap();
 if fresh{d=Document::from_json(&d.to_json()).unwrap();}
 let before=d.sketch_geometry(sketch).unwrap();let prior=d.to_json();
 let update=match op{"point"=>d.sketch_add_point(sketch,[15.,8.],&[]).map(|x|format!("{x:?}")),
 "circle"=>d.try_sketch_add(sketch,Outline::Circle{center:[13.,9.],radius:1.}).map(|x|format!("{x:?}")),
 "line"=>d.sketch_add_curve(sketch,LooseCurve::Line{a:SketchPoint::At([16.,7.]),b:SketchPoint::At([16.,5.])}).map(|x|format!("{x:?}")),
 _=>d.sketch_constrain(sketch,solid_engine::Constraint::Length(1,4.)).map(|x|format!("{x:?}"))};
 let g=d.sketch_geometry(sketch).unwrap();let bytes=d.to_json();let read=Document::from_json(&bytes);
 println!("EDIT {op} reopened={fresh} applied={update:?} pointids={:?}->{:?} curveids={:?} read={:?} same={} built={:?}",before.points.iter().map(|p|p.0).collect::<Vec<_>>(),g.points.iter().map(|p|p.0).collect::<Vec<_>>(),g.curves.iter().map(|p|p.0).collect::<Vec<_>>(),read.as_ref().map(|d|d.items().len()),prior==bytes,MeshEngine::new().build_within(&d.tagged_solid_of(cut).unwrap(),limit()).map(|m|m.volume));
}}}
#[test]fn inclined_grooves_or_a_single_point_on_axis(){
 for tag in ["slope","negative","cone","apex","vertical"]{
 let mut d=Document::new();let ax=if tag=="slope"{[0.8,0.6]}else if tag=="vertical"{[0.,1.]}else{[1.,0.]};let origin=if tag=="slope"{[16.,-8.]}else{[0.,0.]};
 let xy=|(x,r):(f64,f64)|[origin[0]+ax[0]*x-ax[1]*r,origin[1]+ax[1]*x+ax[0]*r];
 let sign=if tag=="negative"{-1.}else{1.};
 let section=|d:&mut Document, p:&[(f64,f64)]|{let id=d.add_sketch(Plane::Xy);let pts:Vec<_>=p.iter().map(|&(x,r)|xy((x,sign*r))).collect();let mut segs:Vec<_>=pts.iter().skip(1).map(|&to|Segment::Line{to}).collect();segs.push(Segment::Line{to:pts[0]});d.sketch_add_path(id,pts[0],&segs,&[]).unwrap();let a=if tag=="vertical"{RevolveAxis::Vertical}else{let line=d.sketch_add_curve(id,LooseCurve::Line{a:SketchPoint::At(xy((-23.,0.))),b:SketchPoint::At(xy((23.,0.)))}).unwrap();assert!(d.revolve_centrelines(id).contains(&line));RevolveAxis::Line(line)};(id,a)};
 let(s,a)=section(&mut d,&[(-20.,0.),(20.,0.),(20.,12.),(-20.,12.)]);let top=d.revolve_on(s,a,360.).unwrap();let(v,p):(_,Vec<_>)=match tag{"cone"=>(PI*10.*64./3.,vec![(-3.,0.),(7.,0.),(7.,8.)]),"apex"=>(PI*10.*(64.-16.)/3.,vec![(-3.,0.),(7.,4.),(7.,8.)]),_=>(PI*4.*(144.-81.),vec![(4.,9.),(8.,9.),(8.,14.),(4.,14.)])};
 let(id,axis)=section(&mut d,&p);let stock=vol(&d,top);let hand=PI*144.*40.-v;let before=d.to_json();match perform(&mut d,id,axis,360.,&mut MeshEngine::new()){Ok((cut,_))=>{let mesh=MeshEngine::new().build_within(&d.tagged_solid_of(cut).unwrap(),limit()).unwrap();println!("OBLIQUE {tag} before={stock} result={} exact={} hand={hand} delta={} reason={:?}",mesh.volume,mesh.exact,mesh.volume-hand,mesh.approximation_reason());},Err(e)=>println!("OBLIQUE {tag} REFUSED {e}, before={stock} hand={hand} unchanged={}",before==d.to_json())}
 }}
