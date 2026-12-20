from pathlib import Path
import os,sys
D=Path(os.environ["D"]); P=D.parent
trial=sys.argv[1]=='trial'
sc=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=sc.read_text()
if trial:
 old=(P/'printed.rs').read_text()
 helpers=old[old.index("fn face_samples("):old.index("pub(super) fn verify")]
 s=s.replace('pub(super) fn verify',helpers+'pub(super) fn verify')
 for w in ('0.','t'):
  start=f'if matches_parent_bounded(k, shell, id, mid_sample, pref, {w})? {{'
  assert start in s
  s=s.replace(start,start+'''
                       if std::env::var_os("TRACE_MARGIN").is_some(){
                        let mut tmp=shell.clone();
                        let ss=face_samples(k,&mut tmp,id)?;
                        let kind=match shell.face(id)?.surface.as_ref().unwrap().kind(){SurfaceKind::Plane(_)=>"plane",SurfaceKind::Cone(_)=>"cone",SurfaceKind::BSpline(_)=>"nurbs",SurfaceKind::SurfOfExtrusion(_)=>"extrusion",_=>"other"};
                        eprintln!("FALL\\t{id:?}\\t{kind}\\t{}",surface.is_some());
                        eprintln!("REF\\t{pref:?}");
                        let _=matches_parent_sampled(k,source,parent,&ss,'''+w+''')?;
                       }''')
 s=s.rstrip()[:-1]+f'mod review_cq2_old {{use super::*; include!("{P}/synthetic5.rs");}}\n}}\n'
s+=f'\n#[cfg(test)] include!("{D}/review_cq2_many.rs");\n'
sc.write_text(s)
op=sc.parent.parent/'ops.rs'
op.write_text(op.read_text()+f'\ninclude!("{P}/cpu.rs");\n')
def probe(name):
 p=Path('crates/model/tests/review_cq2_'+name+'.rs')
 assert not p.exists()
 return p
a=(P/'probe.rs').read_text().replace('DISPLAY_FILE',str(Path('crates/engine/tests/support/display.rs').absolute()))
q=D/('review_cq2_'+sys.argv[1]+'.rs')
q.write_text(a)
probe('replay').write_text(f'#[path="{q}"] mod replay;\n')
