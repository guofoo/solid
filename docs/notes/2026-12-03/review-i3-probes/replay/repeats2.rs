use std::f64::consts::PI as RI_PI;
fn ri_mesh(d:&solid_model::Document,id:u64)->std::sync::Arc<solid_engine::Mesh>{
 MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(),crate::worker_failures::GATE_WAIT).unwrap()
}
fn ri_box(s:&mut State,dim:[f64;3],p:[f64;3])->u64{let b=s.doc.add(ShapeKind::Box);
 s.doc.set_shape(b,Shape::Box{width:dim[0],height:dim[1],depth:dim[2]});s.doc.set_position(b,p);b}
fn ri_sk(s:&mut State,id:u64,pt:[f64;3],normal:[f64;3])->(u64,solid_engine::SketchFrame){
 let m=ri_mesh(&s.doc,id);let face=m.face_at(pt,normal).unwrap();let (n,g,p)=m.sketch_support(face as usize).unwrap();
 let frame=m.resolve_sketch_plane(&n,&g,p).unwrap();let sk=s.doc.add_sketch(p);s.doc.attach_sketch(sk,id,n,g,p,(frame.position,frame.rotation)).unwrap();(sk,frame)
}
fn ri_uv(f:solid_engine::SketchFrame,p:[f64;3])->[f64;2]{
 let(a,b,_)=f.axes();[a,b].map(|u|(0..3).map(|k|u[k]*(p[k]-f.position[k])).sum())
}
fn ri_test(kind:&str,tool:PatternTool){
 use solid_engine::{Plane,Outline,Segment,MeshHit,MeshPart};
 let mut s=State::default();
 let (seed,feat,fin,base,delta,lp,ap,an,mp,mn,step)=match kind{
  "rib"=>{
   let sk=s.doc.add_sketch(Plane::Xy);let line=|to|Segment::Line{to};
   s.doc.sketch_add_path(sk,[0.,0.],&[[60.,0.],[60.,6.],[6.,6.],[6.,60.],[0.,60.],[0.,0.]].map(line),&[]).unwrap();
   let stock=s.doc.extrude(sk,80.).unwrap();s.doc.set_extrude(stock,80.,true);
   let tab=ri_box(&mut s,[4.,2.,12.],[-2.,20.,6.]);let part=s.doc.combine(CombineMode::Union,&[stock,tab]).unwrap();
   let (sk,f)=ri_sk(&mut s,part,[-2.,20.,12.],[0.,0.,1.]);
   s.doc.sketch_add_path(sk,ri_uv(f,[6.,36.,12.]),&[line(ri_uv(f,[36.,6.,12.]))],&[]).unwrap();
   let rib=s.doc.commit_built_section(s.doc.revision(),&Kind::Rib{source:part,sketch:sk,thickness:6.,flipped:false}).unwrap();
   let fin=s.doc.fillet(rib,1.,vec![[0.,0.,0.]]).unwrap();
   (rib,rib,fin,54720.+96.-80.*(1.-RI_PI/4.),2700.,[60.,0.,0.],[-2.,21.,0.],None,[-2.,20.,0.],[0.,0.,-1.],9.)
  },
  "radial"=>{
   let c=s.doc.add(ShapeKind::Cylinder);s.doc.set_shape(c,Shape::Cylinder{radius:20.,height:40.});s.doc.set_position(c,[0.;3]);
   let tab=ri_box(&mut s,[50.,2.,50.],[0.,-1.,0.]);let part=s.doc.combine(CombineMode::Union,&[c,tab]).unwrap();
   let m=ri_mesh(&s.doc,part);let point=[20.,-8.,0.];let normal=[1.,0.,0.];let i=m.face_at(point,normal).unwrap();
   let p=m.cylinder_hole_pick(MeshHit{part:MeshPart::Face(i),point,normal}).unwrap().unwrap();let h=s.doc.hole_on_cylinder(part,p,2.).unwrap();s.doc.set_hole(h,2.,Some(3.));
   let fin=s.doc.fillet(h,0.5,vec![[0.,0.,25.]]).unwrap();
   let(k,e)=ri_elliptic(1./20.);let stein=4.*20./3.*(401.*e-399.*k);
   (h,h,fin,40.*400.*RI_PI+2.*(2500.-400.*RI_PI)-50.*0.25*(1.-RI_PI/4.),-(stein-17.*RI_PI),[25.,-1.,25.],[-20.,-8.,0.],Some([-1.,0.,0.]),[23.,0.,0.],[0.,1.,0.],4.)
  },
  _=>{
   let plate=ri_box(&mut s,[100.,10.,60.],[0.;3]);let boss=ri_box(&mut s,[20.,10.,20.],[0.,10.,0.]);
   let mut part=s.doc.combine(CombineMode::Union,&[plate,boss]).unwrap();if kind=="plane"{let floor=ri_box(&mut s,[100.,2.,60.],[0.,-11.,0.]);part=s.doc.combine(CombineMode::Union,&[part,floor]).unwrap();}
   let (seed,feat,delta)=if kind=="plane"{
    let refplane=s.doc.add_reference_plane(solid_model::ReferencePlane{support:solid_model::PlaneSupport::Base(Plane::Xz),offset:20.},vec![]).unwrap();
    let sk=s.doc.add_sketch_on_plane(refplane).unwrap();s.doc.sketch_add_point(sk,[25.,0.],&[]).unwrap();
    let h=s.doc.hole_at_sketch_points(part,sk,solid_model::HoleSpec::default(),4.,None).unwrap();s.doc.set_hole_to_next(h,true);
    (h,h,-40.*RI_PI)
   }else{
    let (sk,f)=ri_sk(&mut s,part,[25.,5.,0.],[0.,1.,0.]);let uv=ri_uv(f,[25.,5.,0.]);
    if kind=="cut" {s.doc.sketch_add(sk,Outline::Circle{center:uv,radius:2.}).unwrap();
      let (root,inner)=s.doc.extrude_on_body(CombineMode::Cut,part,sk,-4.).unwrap();(inner,root,-16.*RI_PI)
    }else{s.doc.sketch_add_point(sk,uv,&[]).unwrap();s.doc.sketch_add_point(sk,ri_uv(f,[25.,5.,4.]),&[]).unwrap();
      let h=s.doc.hole_at_sketch_points(part,sk,solid_model::HoleSpec::default(),2.,Some(4.)).unwrap();(h,h,-8.*RI_PI)}
   };
   let fin=s.doc.fillet(feat,2.,vec![[0.,5.,30.]]).unwrap();
   (seed,feat,fin,64000.+(if kind=="plane"{12000.}else{0.})-400.*(1.-RI_PI/4.),delta,[50.,5.,0.],[10.,10.,10.],None,[-10.,10.,0.],[-1.,0.,0.],10.)
  }
 };
 let m=ri_mesh(&s.doc,fin);println!("BASE {kind} {tool:?} actual={} ref={} exact={}",m.volume,base+delta,m.exact);
 assert!((m.volume-(base+delta)).abs()<0.002);
 s.accept_body(fin,Ok(m));s.selection=vec![seed];
 let start=match tool{PatternTool::Linear=>{pick_on(&mut s,fin,lp,None);s.start_configured_pattern(tool,PatternStart{count:2,step:Some(step)})},
 PatternTool::Circular=>{pick_on(&mut s,fin,ap,an);s.start_configured_pattern(tool,PatternStart{count:2,step:Some(360.)})},
 PatternTool::Mirror=>{pick_on(&mut s,fin,mp,Some(mn));s.start_pattern_on(tool,None)}};
 println!("START {kind} {tool:?} => {start}");
 let msg=finish_pattern(&mut s,start);let pat=s.doc.history_input(fin).unwrap();let result=ri_mesh(&s.doc,fin);
 println!("REPEAT {kind} {tool:?} msg={msg:?} pat={pat} seed={seed} feature={feat} fin={fin} pred={:?} value={} exact={} hand={} tree={:?}",
 s.doc.history_input(pat),result.volume,result.exact,base+2.*delta,s.tree_rows().iter().map(|r|r.name.clone()).collect::<Vec<_>>());
 let centres:Vec<_>=(0..result.edge_info.len()).filter_map(|idx|result.round_edge(idx)).map(|r|(r.center,r.diameter)).collect();
 println!("CENTRES {kind} {tool:?} {centres:?}");
 assert_ne!(pat,feat);assert_eq!(s.doc.history_input(pat),Ok(feat));assert!((result.volume-(base+2.*delta)).abs()<0.002);
}
fn ri_elliptic(k:f64)->(f64,f64){let(mut a,mut b)=(1.,(1.-k*k).sqrt());let mut s=k*k/2.;let mut m=1.;
 for _ in 0..40{let c=(a-b)/2.;s+=m*c*c;let next=(a+b)/2.;b=(a*b).sqrt();a=next;m*=2.;}
 let v=RI_PI/(2.*a);(v,v*(1.-s))}
macro_rules! ri_cases{($k:literal,$l:ident,$c:ident,$m:ident)=>{
 #[test] fn $l(){ri_test($k,PatternTool::Linear);}
 #[test] fn $c(){ri_test($k,PatternTool::Circular);}
 #[test] fn $m(){ri_test($k,PatternTool::Mirror);}
}}
ri_cases!("points",ri2_points_line,ri2_points_ring,ri2_points_mirror);
ri_cases!("plane",ri2_plane_line,ri2_plane_ring,ri2_plane_mirror);
ri_cases!("cut",ri2_cut_line,ri2_cut_ring,ri2_cut_mirror);
ri_cases!("radial",ri2_radial_line,ri2_radial_ring,ri2_radial_mirror);
ri_cases!("rib",ri2_rib_line,ri2_rib_ring,ri2_rib_mirror);

