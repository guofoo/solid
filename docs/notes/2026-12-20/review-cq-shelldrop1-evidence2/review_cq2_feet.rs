#[test] fn review_cq2_feet(){
 run_guarded(|k|{
 for dx in [-0.1,0.,0.1]{
 eprintln!("START foot {dx}");
 let mut src=ops::make_box(k,[80.,60.,40.])?;
 let mut top=open_z_top(k,&mut src,20.)?;
 let id=top.pop().unwrap();
 let mut test=ops::make_box(k,[4.,4.,4.])?;
 ops::place(k,&mut test,[42.+dx,0.,17.],[0.;3])?;
 let id2=open_z_top(k,&mut test,19.)?[0];
 let parents=[(id,Carrier::read(k,&src,id)?)];
 let reason=wall_too_thin(k,&mut src,&[],&parents,&mut test,&HashSet::from([id2]),2.)?;
 eprintln!("FOOT\t{dx}\t{reason:?}");
 }
 for count in [1,2,3]{
 eprintln!("START open {count}");
 let mut src=ops::make_box(k,[80.,60.,40.])?;
 let mut parents=vec![];let mut open=vec![];
 for f in p1::faces(&src,None)?{
 let p=face_internal_point(k,&mut src,f)?;
 if p.z>19.99 || count>=2 && p.z< -19.99 || count==3 && p.x< -39.99 {open.push(f);}
 parents.push((f,Carrier::read(k,&src,f)?));
 }
 let mut out=ops::shell(k,&src,2.,&open)?;
 let mut inner=HashSet::new();
 for f in p1::faces(&out,None)?{
 let p=face_internal_point(k,&mut out,f)?;
 if p.y.abs()<29. && p.x.abs()<39. && p.z.abs()<19.{inner.insert(f);}
 }
 let real=wall_too_thin(k,&mut src,&open,&parents,&mut out,&inner,2.)?;
 let fake=wall_too_thin(k,&mut src,&[],&parents,&mut out,&inner,2.)?;
 eprintln!("LIP\t{count}\t{}\t{real:?}\t{fake:?}",inner.len());
 }
 Ok(())
 });
}
