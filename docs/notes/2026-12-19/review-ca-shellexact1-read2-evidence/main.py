from pathlib import Path
import os,sys,subprocess as sp
r=Path(os.environ['REVIEW'])
a=r/'read2'
target=r/'base/target/release'
deps={p.name[3:].split('-')[0]:p for p in target.rglob('lib*.rlib')}
dirs={p.parent for p in target.rglob('*.dylib')}|{p.parent for p in deps.values()}
def run(args,libs):
 args=['rustc','--edition=2021','-O','-C','codegen-units=4']+args
 for d in dirs:args+=['-L','dependency='+str(d)]
 for name in libs:args+=['--extern',name+'='+str(deps[name])]
 sp.run(args,check=True)
libs=[s.split()[0].replace('-','_') for s in (a/'main/Cargo.toml').read_text().split('[dependencies]')[1].strip().splitlines() if s]
deps['solid_engine']=a/'libsolid_engine.rlib'
run(['--crate-name','solid_engine','--crate-type=rlib',a/'main/src/lib.rs','-o',deps['solid_engine']],libs)
run([a/'cases.rs','-o',a/'current_main'],['solid_engine'])
