from pathlib import Path
import subprocess as sp, os,sys
D=Path(os.environ['D'])
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=sp.check_output(['git','show','HEAD:'+str(p)],text=True)
old=sp.check_output(['git','show','54dcd8fe:'+str(p)],text=True)
legacy=old[old.index("pub(super) fn verify"):old.index("// Near the apex")].replace("fn verify(","fn verify_main(")
if 'old' in sys.argv:
 s=sp.check_output(['git','show','4e4d8471:'+str(p)],text=True)
 p.write_text(s+f'\n#[cfg(test)] mod review_cq2_d {{ use super::*; include!("{D}/review_cq2_d.rs"); }}')
 sys.exit()
a=s[s.index("    fn law_v_cylinder_class_refuses_hidden_bumps()"):s.index("    fn chamfered_cylinder_bevel_bodies(")]
a=a[:a.index("                            if height == 0.0 {")]+'''eprintln!("CYL\\t{case_name}\\t{side_name}\\t{}\\t{height:e}\\t{measured_h:e}\\t{}",p0+elev,verdict.is_none());
 }}}} Ok(()) }); }
'''
a=a.replace('("elevated_deg", 1_usize)','("deg4",2),("cap",6),("past",7)').replace('(0.10, 0.15)','(0.317,0.347)').replace('let mut src = shallow_arc_stock','eprintln!("START {case_name} {side_name} {deg_name} {height}"); let mut src = shallow_arc_stock')
b=s[s.index('            let mut bsrc = ops::make_box(k, [1000.'):s.index('            assert!(\n                proven_d5.is_some()')]
b=b[:b.index('            assert!(')]+'''let h=bout.face(floor_id)?.surface.as_ref().unwrap().evaluate_point(k,hi)?.z+3.;
 let ok=verify(k,&mut bsrc,&bopen,&mut bout,2.)?.is_none();
 for depth in 3..=6 {'''+b[b.index('            let proven_d5'):].replace('                5,','                depth,')+'''eprintln!("DEPTH\\t{f}\\t{h:e}\\t{depth}\\t{}\\t{ok}",proven_d5.is_some());}} Ok(()) }); }
'''
b='''#[test] fn review_cq2_depth(){
 use makepad_csg_brep::nurbs::b_spline_surface::{BSplineSurface,CanonicalSurfaceData};
 run_guarded(|k|{ for f in [0.99,0.994,0.998,1.002] {eprintln!("START depth {f}");
 '''+b.replace('0.998e-10 * u_len','f*1e-10 * u_len')
(D/'review_cq2_cyl.rs').write_text('#[test]\n'+a+b)
s=s.replace('pub(super) fn verify',legacy+'pub(super) fn verify')
s=s.rstrip()[:-1]+'mod review_cq2 { use super::*; '+''.join(f'include!("{D}/review_cq2_{q}.rs");' for q in ['rev','cyl','c','feet','plane','closed','repeat','ext','c2','wedge'])+'} }\n'
s+=f'\n#[cfg(test)] mod review_cq2_d {{ use super::*; include!("{D}/review_cq2_d.rs"); }}'
p.write_text(s)
