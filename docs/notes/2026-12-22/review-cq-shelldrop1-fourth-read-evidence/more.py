from pathlib import Path
import os
d=Path(os.environ['D'])
g=(d/'gap.rs').read_text().replace('let open=open_z_top(k,&mut raw,5.)?;', 'let open:Vec<FaceId>=vec![];').replace('let mut hollow=ops::shell(k,&raw,2.,&open)?;', '''let cut=ops::make_box(k,[36.,36.,6.])?;let copy=ops::copy_body(k,&raw,1)?;let mut hollow=ops::boolean(k,ops::BoolMode::Difference,copy,cut)?;''')
g=g.replace('let res=verify(k,&mut src,&open,&mut out,2.)?;', '''let pref=build_parent_ref(k,&src,base,Some(pc))?.unwrap();
 let mid=face_point_normal(k,&out,floor,out.face(floor)?.uv_domain.mid(),if crate::tess::material_use(&out,floor)?.1{1.}else{-1.})?.unwrap();
 let direct=matches_parent_bounded(k,&out,floor,mid,pref,2.)?;
 let res=verify(k,&mut src,&open,&mut out,2.);''').replace('{r:?}\\t{res:?}', '{r:?}\\t{direct}\\t{res:?}').replace('[1e4,1e5,2e5,5e5,1e6,1e7,1e8,5e8]', '[0.,1e4,5e4,1e5,2e5,5e5,1e6,1e7,1e8,5e8]')
(d/'gap2.rs').write_text(g)
f=(d/'floors.rs').read_text().split('#[test]fn mixed')[0].replace('0.48e-6','0.02e-6').replace('0.,-3.5e-9','0.,0.').replace('0.97,1.001,1.01,1.1,1.3','0.97').replace('0.,1e5,1e7,1e8,5e8,1e9','0.,1e5,5e5,1e6,1e7,2e7,3e7,1e8,5e8,1e9').replace('farcase','farcontrol').replace('farfloors','farcontrols').replace('FAR\\t','CTRL\\t')
(d/'controls.rs').write_text(f)
(d/'allwords.rs').write_text((d/'allafter.rs').read_text().replace('include!("gap.rs");','include!("gap2.rs");include!("controls.rs");'))
