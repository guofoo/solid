import subprocess as sp,os,pathlib,json,sys
p=pathlib.Path(os.environ['REVIEW'])
file=sys.argv[1]
base=len(sys.argv)>2
args=['rustc','--edition=2021','-O',str(p/(file+'.rs')),'-o',str(p/(file+('-base' if base else '')))]
for line in open(p/'base-libs.json' if base else pathlib.Path(os.environ['RECORDS'])/'libs.json'):
 try:d=json.loads(line)
 except ValueError:continue
 for f in d.get('filenames',[]):
  if True:
   args+=['-L','dependency='+os.path.dirname(f)]
   if f.endswith('.rlib') and d['target']['name'] in ['solid_engine','solid_model','makepad_csg_mesh','makepad_csg_math']:args+=['--extern',d['target']['name']+'='+f]
sp.run(args,check=True)
