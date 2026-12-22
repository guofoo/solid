fn farcase(k:&mut Kernel,direction:usize,x:f64,style:&str,ex:f64)->Result<(),BrepError>{
 let t=if style=="tilt"{0.48e-6}else{0.};
 let len=if style=="tilt"{40000.}else{800.};let w=len/2.-2.;
 let dc=ex*1e-6-t*0.99;
 let mut src=ops::make_box(k,[len,len,10.])?;
 let open=open_z_top(k,&mut src,5.)?;
 let under=open_z_top(k,&mut src,-5.)?[0];
 let sk=Sketch::new(vec![Shape::Path{start:[-w,-3.+dc-t],segs:vec![Seg::Line([w,-3.+dc+t]),Seg::Line([w,8.]),Seg::Line([-w,8.])]}]);
 let cut=ops::extrude(k,&sk,&Frame{origin:[-w,0.,0.],u:[0.,1.,0.],v:[0.,0.,1.]},[1.,0.,0.],2.*w)?;
 let base=ops::copy_body(k,&src,1)?;
 let mut out=ops::boolean(k,ops::BoolMode::Difference,base,cut)?;
 let floor=open_z_top(k,&mut out,-3.)?[0];
 if style=="spline"{biquadratic_floor(k,&mut out,floor,0.,-3.5e-9)?;}
 let mut at=[0.;3];at[direction]=x;
 if x!=0.{for b in [&mut src,&mut out]{ops::place(k,b,at,[0.;3])?;}}
 let p=Point3::new(at[0],at[1]+0.99*w,at[2]-5.);
 let test=|b:&mut Body,f|{
 let s=b.face(f)?.surface.as_ref().unwrap();
 let proj=surface_closest_point(k,s,p)?;
 let uv=proj.uvs[0];
 let pt=s.evaluate_point(k,uv)?;
 let inside=face_classify_uv(k,b,f,uv)?==PointClassType::Face;
 Ok::<_,BrepError>((pt.z,inside))};
 let (a,i)=test(&mut src,under)?;let (b,j)=test(&mut out,floor)?;
 let car=Carrier::read(k,&out,floor)?;
 let res=verify(k,&mut src,&open,&mut out,2.)?;
 eprintln!("FAR\t{style}\t{direction}\t{x}\t{ex}\t{}\t{}\t{:?}\t{:?}",b-a-2.,i&&j,car.map(|v|v.kind),res);
 Ok(())
}
#[test]fn farfloors(){run_guarded(|k|{
 for style in ["tilt","spline"]{for direction in 0..3{for x in [0.,1e5,1e7,1e8,5e8,1e9]{for e in [0.97,1.001,1.01,1.1,1.3]{
 eprintln!("BEGIN {style} {direction} {x} {e}");if let Err(e)=farcase(k,direction,x,style,e){eprintln!("FERR {e:?}")};
 }}}}
 Ok(())});}
#[test]fn mixed(){run_guarded(|k|{
 for rise in [0.,1.5e-6]{
 eprintln!("BEGIN mixed {rise}");
 let mut src=ops::make_box(k,[40.,40.,10.])?;let open=open_z_top(k,&mut src,5.)?;
 let cut=ops::make_box(k,[36.,36.,6.])?;let base=ops::copy_body(k,&src,1)?;
 let mut out=ops::boolean(k,ops::BoolMode::Difference,base,cut)?;
 let f=open_z_top(k,&mut out,-3.)?[0];if rise!=0.{biquadratic_floor(k,&mut out,f,rise,-rise)?;}
 eprintln!("MIX {rise} {:?}",verify(k,&mut src,&open,&mut out,2.)?);
 }Ok(())});}
