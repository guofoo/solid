from pathlib import Path
p=Path('vendor/csg_brep/src/offset/offset_executive/p2.rs')
s=p.read_text()
i=s.index('    pub fn do_extended_offset(')
j=s.index('    /// Not upstream',s.index('Ok(result)',s.index('let remove_after_merge',i)))
r=s[i:j]
for a,label in [('let mapped =','offset'),('// Not upstream (opt-in, fork source','mated'),('if kernel.fixes.offset_resolve_crossing_loops','extended'),('let mut result = self.piecewise_merge','trim'),('let remove_after_merge','merged'),('if kernel.fixes.offset_stitch_at_body_tolerance','excess'),('let _ = self.take_offset_brep();','stitched')]:
 assert a in r,a
 b='self.offset_brep().unwrap()' if label not in ('merged','excess','stitched') else '&result'
 r=r.replace(a,f'if std::env::var_os("SFTRACE").is_some() {{ sf_trace(kernel,{b},"{label}")?; }}\n            '+a,1)
p.write_text(s[:i]+r+s[j:]+'''
fn sf_trace(kernel:&Kernel,b:&Brep,label:&str)->Result<()>{
    use crate::topology::{face::p4,edge};
    for f in bp1::faces(b,None)? {
        let mut pts=Vec::new();
        for v in p4::vertices(b,f,None,false,None)? {
            let p=b.vertex(v)?.point;
            pts.push(format!("{}:{:.9},{:.9},{:.9}",v.index(),p.x,p.y,p.z));
        }
        eprintln!("STAGE\\t{label}\\t{}\\t{}",f.index(),pts.join(" "));
        for e in p4::edges(b,f,None,false,None)? {
            if let Some(c)=edge::curve(b,e)? {
                let t=edge::interval(b,e)?;
                let a=c.evaluate_point(kernel,t.min())?;
                let z=c.evaluate_point(kernel,t.max())?;
                if a.x>60. && a.y.abs()<5. || z.x>60. && z.y.abs()<5. {
                    eprintln!("CURVE\\t{label}\\t{}\\t{}\\t{:.9},{:.9},{:.9} {:.9},{:.9},{:.9}",f.index(),e.index(),a.x,a.y,a.z,z.x,z.y,z.z);
                }
            }
        }
    }
    Ok(())
}
''')
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
a='        let surface = Carrier::read(k, shell, id)?;'
s=s.replace(a,a+'''
        if std::env::var_os("SFTRACE").is_some() {
            let mut pts=Vec::new();
            for v in face::p4::vertices(shell,id,None,false,None)? {
                let p=shell.vertex(v)?.point;
                pts.push(format!("{}:{:.10},{:.10},{:.10}",v.index(),p.x,p.y,p.z));
            }
            let (area,_)=makepad_csg_brep::mass::integrator::properties::face_centroid(k,&mut shell.clone(),id,1e-9)?;
            eprintln!("FACE\\t{}\\t{area}\\t{}\\t{surface:?}",id.index(),pts.join(" "));
        }
''',1)
p.write_text(s)
