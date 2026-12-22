from pathlib import Path
import os
d=Path(os.environ['D']);b=d.parent/'read3';a=d.parent/'read2'
r=(d/'repeat.rs').read_text()
r=r.replace('use solid_engine::*;','use solid_engine::*;use solid_model::Kind;')
t=(a/'review_cq2_trial.rs').read_text()
r+='''
#[test]fn tracked(){
 for f in include_str!(concat!(env!("P"),"/read2/parts")).lines(){
 let doc=Document::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(f).as_path()).unwrap();
 for it in doc.items().iter().filter(|it|matches!(it.kind,Kind::Shell{..})){
 let key=format!("part_{f}_{}",it.id);eprintln!("BEGIN {key}");measure(&key,doc.tagged_solid_of(it.id).unwrap());
 }
 }}
'''
f=(a/'review_cq2_f.rs').read_text()
r+=f[f.index('fn fsolid'):f.index('fn fbuild')]+'''fn fbuild(s:Solid,name:&str){eprintln!("BEGIN {name}");measure(name,s);}
'''+f[f.index('#[test] fn sides'):]
r+='\n'+(b/'review_cq3_engine.rs').read_text().split('#[test]')[1].replace('fn real','#[test] fn real')
r+='\n'+(d/'routes.rs').read_text().split('use solid_model::Document;')[1]
(d/'prior.rs').write_text(r)
(d/'arc.rs').write_text((b/'review_cq3_matrix.rs').read_text())
