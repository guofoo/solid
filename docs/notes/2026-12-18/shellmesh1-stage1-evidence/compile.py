import os,pathlib,subprocess,sys
p=pathlib.Path(os.environ["P"])
cmd=['rustc','--edition=2021','-O','-C','codegen-units=4']
for r in pathlib.Path('target/release/build').glob('*/*/out/*.*'):
 if r.suffix not in ['.dylib','.rlib']:continue
 cmd+=['-L','dependency='+str(r.parent)]
 name=r.name[3:].split('-')[0]
 if name in ['makepad_csg_'+x for x in ['math','mesh','graph','exact','cad','boolean']]:cmd+=['--extern',name+'='+str(r)]
cmd+=['--cfg','feature="threads"',str(p/sys.argv[1]),'-o',str(p/sys.argv[2])]
sys.exit(subprocess.run(cmd).returncode)
