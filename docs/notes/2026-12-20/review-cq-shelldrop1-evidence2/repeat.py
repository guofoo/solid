from pathlib import Path
import os
d=Path(os.environ['D'])
s=(d/'review_cq2_rev.rs').read_text()
s=s[s.index('fn revolve_case'):].replace('revolve_case','repeat_case').replace('review_cq2_rev','review_cq2_repeat')
s=s.replace('chamfered_cylinder_bevel_bodies(k)?;','if kind=="closed"{closed_bevel(k,shift)?}else{chamfered_cylinder_bevel_bodies(k)?};')
s=s.replace('let newo=o+x*shift;', 'let newo=if kind=="closed"{o}else{o+x*shift};')
s=s.replace('let ok=verify(k,','let ok=verify(k,')
s=s.replace('if !r.surface.point_within(pt,nn,2.){missed+=1;}', '''if !r.surface.point_within(pt,nn,2.){missed+=1;}
 if j==8 || j==24{
 let vv=if kind=="reverse"{peak.y}else{d.mid().y};
 let uv=Point2::new(u,vv);
 let s=if parent{&src}else{&out};let id=if parent{p}else{c};
 let plane=s.face(id)?.uv_domain;
 let p_uv=Point2::new(plane.min().x+(plane.max().x-plane.min().x)*j as f64/32.,if kind=="reverse"{peak.y}else{plane.mid().y});
 let material=if crate::tess::material_use(s,id)?.1{1.}else{-1.};
 let (point,normal)=face_point_normal(k,s,id,p_uv,material)?.unwrap();
 let rel=point-origin;let rv=rel-axis*rel.dot(axis);
 let expect=(rv.unitize()?-axis*slope)*(sign/slope.hypot(1.)*if parent{1.}else{-1.});
 let angle=normal.cross(expect).length().atan2(normal.dot(expect));
 let around=normal.dot(expect);
 let cls=face_classify_uv(k,if parent{&mut src.clone()}else{&mut out.clone()},id,p_uv);
 eprintln!("AXIS\\t{kind}\\t{parent}\\t{shift:e}\\t{tilt:e}\\t{j}\\t{point:?}\\t{normal:?}\\t{expect:?}\\t{around}\\t{angle:e}\\t{cls:?}\\t{uv:?}\\t{o:?}\\t{origin:?}");
 }
'''.replace("let cls=face_classify_uv(k,if parent{&mut src.clone()}else{&mut out.clone()},id,p_uv);","let mut check=s.clone();let cls=face_classify_uv(k,&mut check,id,p_uv);"))
s=s.replace('let old=verify_main', '''let valid=face_classify_uv(k,if parent{&mut src}else{&mut out},f,uv(0.25,if kind=="reverse"{(lo+hi)/2.}else{0.5}));
 eprintln!("VALID {valid:?}");
 let old=verify_main''')
s=s[:s.index(' for q in [0.5')]+''' for q in [0.5,0.9,1.,1.1]{
 let shift=q*DIST/(2.+1./2f64.sqrt());
 let turn=q*ANGLE/2.;
 for (mode,s,a) in [("shift_b",shift,0.),("tilt_b",0.,turn),("both_b",shift,turn)]{go(mode,false,4,0.,s,a);}
 }
 for parent in [false,true]{go("reverse",parent,4,0.,0.,0.);}
 for shift in [0.,1e-9,1e-8,2.5e-7,4.0e-7]{go("closed",false,4,0.,shift,0.);}
 Ok(())
 });
}
'''
(d/'review_cq2_repeat.rs').write_text(s)
