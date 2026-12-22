import os,sys
from pathlib import Path
d=Path(os.environ['D'])
p=Path('crates/engine/src/mesh_engine.rs')
c=sys.argv[1]
if c=='L3':p=p.with_name('exact.rs')
bak=d/(c+'.orig')
if len(sys.argv)>2:
 p.write_bytes(bak.read_bytes());sys.exit()
s=p.read_text()
if c=='L3':
 a=s[s.index('        let area: f64 = mesh.triangles.iter()',s.index('fn chamfer_as_before')):s.index('        Ok(Some(ChamferAsBefore {')]
 b=''
else:
 a,b={
'T1':('Ok(cut) if run.as_ref().is_some_and','Ok(cut) if false && run.as_ref().is_some_and'),
'T2':('fn cuts_whole_run(result: &TriMesh, runs: &[Vec<P3>], size: f64) -> bool {','if true {return true;}'),
'T3':('run.as_ref().filter(|_| engine.as_before_allowed)','run.as_ref().filter(|_| false)'),
'T4':('removed.abs() * (1.5 * most - 1.).max(1. - 0.5 * least).max(1.)','removed.abs()'),
'T5':('fn moved(mesh: &Arc<TriMesh>, rows: [[f64; 4]; 3]) -> Arc<TriMesh> {','if true {return mesh.clone();}'),
'T6':('picks.finish_runs.push(crate::FinishRun { owner, picked: run.picked, edges: run.edges(), length: run.length() });',''),
'T7':('_ if refused && self.as_before_built =>','_ if false && refused && self.as_before_built =>'),
'T8':('self.as_before_allowed = as_before_offered(why);','self.as_before_allowed = true;'),
'N1':('fn chamfer_chain_entry(solid: &Solid, reason: Option<&Approximation>) -> bool {','if true {return chamfer_size_refusal(reason);}'),
'N2':('Some(Approximation::Triangles | Approximation::TriangleBudget | Approximation::Volume | Approximation::Finish) => true,','Some(Approximation::Triangles | Approximation::TriangleBudget | Approximation::Volume | Approximation::Finish) => false,'),
'N3':('Some(cause) if !refused &&','Some(cause) if false && !refused &&'),
'N4':('picks.at_size = true;','picks.at_size = false;'),
'N5all':('if reason.given_up().is_some() || *reason == Approximation::MeshOnly {','if false {'),
'N5':('if reason.given_up().is_some() || *reason == Approximation::MeshOnly {','if *reason == Approximation::MeshOnly {')
 }[c]
 if c in ('T2','T5','N1'): b=a+b
assert a and s.count(a)==1,(c,a,s.count(a))
bak.write_bytes(p.read_bytes());p.write_text(s.replace(a,b))
