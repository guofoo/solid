from pathlib import Path
import csv,os,difflib
d=Path(__file__).parent
q=d.parent/'notes-stage4/review-dq-shellcover1-evidence'
dq=(q/'review_dq_probe.rs').read_text()
def lines(a,b):return '\n'.join(dq.splitlines()[a-1:b])+'\n'
m=Path('crates/model/tests/shell_documents/main.rs').read_text()
c=Path('crates/model/tests/shell_documents/cover.rs').read_text()
f=Path('crates/engine/tests/shell_flat/table.rs').read_text()
out='''#![allow(unused)]
use solid_engine::*;
use solid_model::{CombineMode,Document,ItemId,LooseCurve,Shape,ShapeKind,SketchPoint::At};
use std::time::Duration;
#[path="../../engine/tests/shell_flat/stocks.rs"]
mod stocks;
fn probe(key:String,solid:Solid,mesh:bool){
 eprintln!("CASE\\t{key}");
 let mut e=if mesh {MeshEngine::mesh_only()}else{MeshEngine::new()};
 match e.build_within(&solid,Duration::from_secs(120)){
 Ok(m)=>eprintln!("OUT\\t{} {}",if m.exact{"exact"}else{"tri"},m.volume),
 Err(e)=>eprintln!("OUT\\t{}",e.message)
 }
}
'''
out+=m[m.index('fn stock('):m.index('#[test]')]
out+=c[c.index('fn face('):c.index('fn ray(')]
out+=c[c.index('fn check(k:'):c.index('    let built =\n        MeshEngine::new()')]+'''    probe(format!("grid {case}"),d.tagged_solid_of(id).unwrap(),false);
}
'''
out+=lines(314,341)
out+=f[f.index('const SHAPES'):f.index('pub(super) fn check')]
out+='#[test] fn replay(){\n'
def rows(name):
 return list(csv.DictReader(open(d.parent/'s3'/(name+'.tsv')),delimiter='\t'))
for r in rows('gridMain'):
 if 'A picked face' in r['words']:
  out+='check("{stock}","{pick}",{t}f64,{X}f64,{Y}f64);\n'.format(**r)
for table in ['shell_flat','shell_documents']:
 ids=[int(r['key'].split('-')[-1])-1 for r in rows('shell_flat') if 'A picked face' in r['newReadV'] and 'flat_stocks' in r['key']]
 assert len(ids)==28
 out+='for (source,id) in ['+','.join('("generated",'+str(i)+')' for i in ids)+','+','.join('("fallback",'+str(i)+')' for i in [2170,2171,2126,2127,2154,2155,2166,2167,2168,2169,2172,2173,2174,2175,2178,2179])+'] {\n'
 out+='''let t=WALLS[(id/28)%4];let c=t*RATIOS[(id/2)%14];let n=1+id%2;
 let g=[1.,0.1,10.][(id/112)%3];let k=SHAPES[id/336];
 let solid=stocks::make(k,t,c,n,g);
'''
 if table=='shell_documents':out+='let solid=try_input(solid).unwrap();\n'
 out+='probe(format!("'+table+' {source} {id} {k} g{g} t{t} c{c} n{n}"),solid,true);}\n'
out+=dq[dq.index('    let cells12 ='):dq.index('        let sm = build_with_cap(&stock_s).unwrap();',dq.index('    let cells12 ='))]
out+='''for mesh in [true,false]{probe(format!("DQ cell_{cid} mesh={mesh}"),shell_s.clone(),mesh);}}
'''
for pick,sh,name in [(750,759,'pocket_rim4'),(805,814,'pocket_floor4'),(847,856,'thin_lip4'),(889,897,'narrow_boss6')]:
 part=lines(718,pick-2)
 out+=part[part.rindex('\n    {\n'):]+lines(pick,pick+1)+'if t<'+('3.' if pick==889 else '2.')+' {continue;}\n'+lines(sh,sh)+'probe(format!("DQ '+name+' {t}"),sh,false);}}\n'
out+=lines(926,929)+lines(943,950)+'''for (dname,dir) in [("diagPPP",[1.,1.,1.]),("diagNPN",[-1.,1.,-1.])]{
 let d=1e6;\n'''+lines(961,965)+'''probe(format!("DQ {label}"),shell_s,false);}}
'''
(d/'replay.rs').write_text(out)
def put(p,items):
 p='crates/engine/src/'+p
 s=Path(p).read_text()
 r=s
 for key,expr in items:
  assert r.count(key)==1
  r=r.replace(key,expr+'\n'+key)
 return ''.join(difflib.unified_diff(s.splitlines(True),r.splitlines(True),'a/'+p,'b/'+p))
trace=put('shell/direct/mod.rs',[('        return Err(super::aperture::covered());','        eprintln!("TRACE\\tdirect {} {}",body.as_ref().unwrap().triangle_count(),body.as_ref().is_some_and(super::closed));')])
trace+=put('mesh_engine.rs',[('                if !crate::shell::closed(&mesh) {','                eprintln!("TRACE\\tmesh {} {}",mesh.triangle_count(),crate::shell::closed(&mesh));')])
trace+=put('exact/recipe.rs',[('                if !crate::shell::closed(&result) {','                eprintln!("TRACE\\texact {} {}",result.triangle_count(),crate::shell::closed(&result));')])
trace+=put('shell/aperture.rs',[('        return Err(covered());','        eprintln!("TRACE\\tcovered {} {}",result.triangle_count(),super::closed(result));')])
(d/'trace.diff').write_text(trace)
