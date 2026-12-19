import json,os,pathlib,subprocess
p=pathlib.Path(os.environ['REPORT'])
cmd=['rustc','--edition=2021','-O',str(p/'integrals.rs'),'-o',str(p/'integrals')]
for row in open(p/'stage2libs.json'):
 d=json.loads(row)
 for f in d.get('filenames',[]):
  cmd+=['-L','dependency='+os.path.dirname(f)]
  if f.endswith('.rlib') and d['target']['name'] in ['solid_engine','solid_model']: cmd+=['--extern',d['target']['name']+'='+f]
subprocess.run(cmd,check=True)
