from pathlib import Path
import os
root=Path(os.environ['REVIEW'])/'candidate'
def alter(f,old,new):
 p=root/f
 data=p.read_text()
 assert data.count(old)==1,old
 p.write_text(data.replace(old,new))
alter('Cargo.toml','exclude = [','exclude = ["lab/facade", ')
alter('lab/facade/Cargo.toml','"../csg_brep"','"../../vendor/csg_brep"')
alter('crates/engine/Cargo.toml','../../vendor/csg_brep_model','../../lab/facade')
alter('lab/facade/src/engine.rs','for &(cf, _) in &copy_non_plane {','for &(cf, _) in &copy_non_plane { if std::env::var_os("SKIP_AREA").is_some(){continue;}')
alter('lab/facade/src/engine.rs','let gap = query::trim_gap(k, copy, ce, cf);','''let mut gap = query::trim_gap(k, copy, ce, cf);
if std::env::var_os("DENSE").is_some(){
 let other=query::audit_line(k,copy,ce,cf);
 eprintln!("GAP {} {} {:?} {:?}",oe.index(),orig_fid,gap,other);
 if let Some(x)=other{gap=Some(x);}
}
''')
alter('lab/facade/src/engine.rs','Answer::Display(DisplayProperties {\n                    volume,','''eprintln!("MAP {} {} {} {}",faces.len(),non_plane_flat_faces.len(),non_plane_flat_trim_gaps.len(),non_plane_flat_trim_gaps.values().filter(|v|v.is_none()).count());
                Answer::Display(DisplayProperties {
                    volume,''')
alter('lab/facade/src/ops.rs','if PROMOTE_LOFT_PLANES.load','if std::env::var_os("OFF").is_none() && PROMOTE_LOFT_PLANES.load')
